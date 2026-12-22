import os,subprocess,time,socket,json,statistics
T=os.environ['TMPDIR']; W=T+'/ab030'
arms={'0.1.30 installed':T+'/pub030/inst-line/bin/rusterpret','0.1.30 built here':T+'/ab9a0/target/release/rusterpret','0.1.31':T+'/measure-wt29/target/release/rusterpret'}
src=open(W+'/fib.rs').read()
def get(port,q):
    s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET /?x={q} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
    b=b''
    while True:
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); return b
def run(name,binary,port):
    tag=name.replace(' ','-'); site=f'{W}/s2-{tag}'; os.makedirs(site,exist_ok=True); f=site+'/page.rs'
    open(f,'w').write(src)
    starts=[]
    for _ in range(20):
        t=time.perf_counter()
        p=subprocess.Popen([binary,'serve',f,'--port',str(port)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=f'{W}/c2-{tag}'))
        while True:
            l=p.stdout.readline()
            if l.startswith(b'http://') or not l: break
        starts.append((time.perf_counter()-t)*1000); p.terminate(); p.wait()
    p=subprocess.Popen([binary,'serve',f,'--port',str(port)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=f'{W}/c2-{tag}'))
    try:
        while True:
            l=p.stdout.readline()
            if l.startswith(b'http://') or not l: break
        get(port,27); xs=[]
        for r in range(30):
            t=time.perf_counter(); b=get(port,27); xs.append((time.perf_counter()-t)*1000)
            assert b' 200 ' in b.split(b'\r\n')[0]+b' '
        return sorted(starts)[10],sorted(xs)[15]
    finally:
        p.terminate(); p.wait()
names=list(arms)
for n in names: run(n,arms[n],29733)
res={n:[] for n in names}
for r in range(6):
    order=names[r%3:]+names[:r%3]
    for n in order:
        res[n].append(run(n,arms[n],29733)); print(r,n,[round(x,3) for x in res[n][-1]],flush=True)
for n in names:
    s=[x[0] for x in res[n]]; f=[x[1] for x in res[n]]
    print(n,'| start medians',round(min(s),3),'to',round(max(s),3),'| fib(27) medians',round(min(f),3),'to',round(max(f),3))
json.dump(res,open(W+'/result2.json','w'),indent=1)
