import os,subprocess,time,socket,json,shutil,fcntl
T=os.environ['TMPDIR']; W=T+'/cold032'
binary=T+'/measure-wt29/target/release/rusterpret'
page='pub fn run() -> i32 {\n    6 * 7\n}\n'
def get(port):
    s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
    b=b''
    while True:
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); return b
out=[]
for r in range(3):
    cache=f'{W}/late-cache'; site=f'{W}/late-site'
    shutil.rmtree(cache,ignore_errors=True); os.makedirs(site,exist_ok=True); open(site+'/index.rs','w').write(page)
    v=subprocess.run([binary,'--version'],capture_output=True,text=True).stdout.split()[1]
    ch=[l.split('"')[1] for l in open(T+'/wt31/rust-toolchain.toml') if l.startswith('channel')][0]
    host=[l.split()[1] for l in subprocess.run(['rustc','-vV'],capture_output=True,text=True,cwd=T+'/wt31').stdout.splitlines() if l.startswith('host:')][0]
    folder=f'{cache}/{v}-2-{ch}-{host}'; os.makedirs(folder,exist_ok=True)
    lock=open(folder+'/lock','w'); fcntl.flock(lock,fcntl.LOCK_EX)
    t=time.perf_counter()
    p=subprocess.Popen([binary,'serve',site+'/index.rs','--port','29733','--cargo-limit','30','--analysis-limit','60'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=cache))
    while True:
        l=p.stdout.readline()
        if l.startswith(b'http://') or not l: break
    start=time.perf_counter()-t
    fcntl.flock(lock,fcntl.LOCK_UN); lock.close()
    try:
        t=time.perf_counter(); b=get(29733); first=time.perf_counter()-t
        assert b.endswith(b'42'),b[-200:]
        t=time.perf_counter(); b=get(29733); second=(time.perf_counter()-t)*1000
    finally:
        p.terminate(); p.wait()
    line=f'run {r}: start with the lock held for longer than the limit of 30 s {start:.3f} s, first request (prepares the library in the background) {first:.3f} s, next request {second:.3f} ms'
    print(line,flush=True); out.append(line)
open(W+'/late.txt','w').write('\n'.join(out)+'\n')
