import os,subprocess,time,socket,json
T=os.environ['TMPDIR']; W=T+'/ab030'
arms={'0.1.30 installed':T+'/pub030/inst-line/bin/rusterpret','0.1.30 built here':T+'/ab9a0/target/release/rusterpret','0.1.31':T+'/measure-wt29/target/release/rusterpret'}
src='pub fn run(x: u64) -> u64 {\n    let mut i = 0u64;\n    loop {\n        i = i.wrapping_add(x);\n    }\n}\n'
def get(port):
    s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET /?x=1 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
    b=b''
    while True:
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); return b
def run(name,binary,port):
    tag=name.replace(' ','-'); site=f'{W}/s3-{tag}'; os.makedirs(site,exist_ok=True); f=site+'/page.rs'
    open(f,'w').write(src)
    p=subprocess.Popen([binary,'serve',f,'--port',str(port)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=f'{W}/c2-{tag}'))
    try:
        while True:
            l=p.stdout.readline()
            if l.startswith(b'http://') or not l: break
        b=get(port); assert b'step limit' in b, b[-200:]
        xs=[]
        for r in range(10):
            t=time.perf_counter(); get(port); xs.append((time.perf_counter()-t)*1000)
        return sorted(xs)[5]
    finally:
        p.terminate(); p.wait()
names=list(arms); res={n:[] for n in names}
for r in range(6):
    for n in names[r%3:]+names[:r%3]:
        res[n].append(run(n,arms[n],29733))
for n in names: print(n,'| step limit medians',round(min(res[n]),3),'to',round(max(res[n]),3),flush=True)
json.dump(res,open(W+'/result3.json','w'),indent=1)
