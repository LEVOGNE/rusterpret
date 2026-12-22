import os,subprocess,time,socket,sys,json,statistics
T=os.environ['TMPDIR']; W=T+'/ab030'
arms={'0.1.31 installed':T+'/pub031/inst-line/bin/rusterpret','0.1.31 built here':T+'/ab9a0/target/release/rusterpret','0.1.32':T+'/measure-wt29/target/release/rusterpret'}
src=open(W+'/abstractions.rs').read(); var=src+'\n'
def get(port):
    s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET /?x=7 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
    b=b''
    while True:
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); return b
def run(name,binary,port):
    site=f'{W}/s4-{name.replace(" ","-")}'; os.makedirs(site,exist_ok=True); f=site+'/page.rs'
    open(f,'w').write(src)
    log=open(f'{W}/l4-{name.replace(" ","-")}.txt','a')
    p=subprocess.Popen([binary,'serve',f,'--port',str(port)],stdout=log,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=f'{W}/c4-{name.replace(" ","-")}'))
    try:
        for _ in range(600):
            try: socket.create_connection(('127.0.0.1',port)).close(); break
            except OSError: time.sleep(0.1)
        open(f,'w').write(var); assert b' 200 ' in get(port).split(b'\r\n')[0]+b' '
        xs=[]
        for r in range(300):
            open(f,'w').write(src if r%2==0 else var)
            t=time.perf_counter(); b=get(port); xs.append((time.perf_counter()-t)*1000)
            h=b.split(b'\r\n\r\n')[0].lower()
            assert b' 200 ' in h.split(b'\r\n')[0]+b' ' and b'x-rusterpret-prepared: fresh' in h, h[:300]
        return xs
    finally:
        p.terminate(); p.wait()
res={k:[] for k in arms}
orders=[list(arms)[i:]+list(arms)[:i] for i in range(3)]
for i,name in enumerate(arms): run(name,arms[name],29733)
for r in range(5):
    for name in orders[r%3]:
        xs=run(name,arms[name],29733); xs.sort()
        res[name].append({'median':xs[len(xs)//2],'p95':xs[round(0.95*(len(xs)-1))],'load':open('/proc/loadavg').read().split()[0]})
        print(r,name,round(xs[len(xs)//2],3),round(xs[round(0.95*(len(xs)-1))],3),res[name][-1]['load'],flush=True)
json.dump(res,open(W+'/result4.json','w'),indent=1)
for k,v in res.items():
    m=[x['median'] for x in v]; print(k,'medians',round(min(m),3),'to',round(max(m),3),'mean',round(statistics.mean(m),3))
