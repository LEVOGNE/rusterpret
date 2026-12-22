import os,subprocess,time,socket,json,shutil,fcntl
T=os.environ['TMPDIR']; W=T+'/cold032'
arms={'0.1.31 as installed':T+'/pub031/inst-line/bin/rusterpret','0.1.32':T+'/measure-wt29/target/release/rusterpret'}
page='pub fn run() -> i32 {\n    6 * 7\n}\n'
def get(port):
    s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
    b=b''
    while True:
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); return b
def serve(binary,cache,site,extra=()):
    t=time.perf_counter()
    p=subprocess.Popen([binary,'serve',site+'/index.rs','--port','29733',*extra],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=cache))
    while True:
        l=p.stdout.readline()
        if l.startswith(b'http://') or not l: break
    return p,(time.perf_counter()-t)
res={n:{'cold start s':[], 'first request ms':[], 'start without the library s':[], 'request that prepares it s':[]} for n in arms}
names=list(arms)
for r in range(3):
    for n in (names if r%2==0 else names[::-1]):
        tag=n.split()[0]; cache=f'{W}/cache-{tag}'; site=f'{W}/site-{tag}'
        shutil.rmtree(cache,ignore_errors=True); os.makedirs(site,exist_ok=True); open(site+'/index.rs','w').write(page)
        p,took=serve(arms[n],cache,site)
        t=time.perf_counter(); b=get(29733); first=(time.perf_counter()-t)*1000
        assert b.endswith(b'42'),b[-80:]
        p.terminate(); p.wait()
        res[n]['cold start s'].append(took); res[n]['first request ms'].append(first)
        # start while the lock is held for 2 s beyond a cargo limit of 1 s, then a request prepares the library
        shutil.rmtree(cache,ignore_errors=True)
        folder=[d for d in [None]]
        p0,_=serve(arms[n],cache,site); p0.terminate(); p0.wait()
        lib=[d for d in os.listdir(cache)][0]; shutil.rmtree(cache+'/'+lib+'/library',ignore_errors=True)
        for f in ('ready',):
            try: os.remove(cache+'/'+lib+'/'+f)
            except FileNotFoundError: pass
        if n.startswith('0.1.32'):
            lock=open(cache+'/'+lib+'/lock','w'); fcntl.flock(lock,fcntl.LOCK_EX)
            p,took=serve(arms[n],cache,site,('--cargo-limit','1'))
            fcntl.flock(lock,fcntl.LOCK_UN); lock.close()
            p.terminate(); p.wait()
            p,took2=serve(arms[n],cache,site)  # for comparison: a plain start that prepares
            res[n]['start without the library s'].append(took)
            t=time.perf_counter(); b=get(29733); res[n]['request that prepares it s'].append(time.perf_counter()-t)
            p.terminate(); p.wait()
        print(r,n,{k:round(v[-1],3) for k,v in res[n].items() if v},flush=True)
json.dump(res,open(W+'/result.json','w'),indent=1)
for n in names:
    for k,v in res[n].items():
        if v: print(n,'|',k,'|',' '.join(f'{x:.3f}' for x in v))
