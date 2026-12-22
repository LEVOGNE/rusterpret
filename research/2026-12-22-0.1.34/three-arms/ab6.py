import os,subprocess,time,socket,json,statistics
T=os.environ['TMPDIR']; W=T+'/ab034'
arms={'0.1.33 installed':T+'/pub033/inst-line/bin/rusterpret','0.1.33 built here':T+'/measure-wt29/target/release/rusterpret','0.1.33 numbered 0.1.34':W+'/w-v/target/release/rusterpret','0.1.34 without W11':W+'/w-now11/target/release/rusterpret','0.1.34 without W9':W+'/w-now9/target/release/rusterpret','0.1.34':T+'/wt34/target/release/rusterpret'}
pages=['collections','integers']
class Arm:
    def __init__(self,name,binary): self.name,self.binary=name,binary; self.key=name.replace(' ','-')
    def get(self,port,page):
        s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET /{page}?x=39 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
        b=b''
        while True:
            c=s.recv(65536)
            if not c: break
            b+=c
        s.close(); return b
    def run(self,port,count):
        site=f'{W}/site'; os.makedirs(site,exist_ok=True)
        for p in pages: open(f'{site}/{p}.rs','w').write(open(f'{W}/{p}.rs').read())
        log=open(f'{W}/log-{self.key}.txt','a')
        p=subprocess.Popen([self.binary,'serve',site,'--port',str(port)],stdout=log,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=f'{W}/cache'))
        try:
            for _ in range(900):
                try: socket.create_connection(('127.0.0.1',port)).close(); break
                except OSError: time.sleep(0.1)
            out={}
            for page in pages:
                for _ in range(20): assert b' 200 ' in self.get(port,page)[:20]
                xs=[]
                for _ in range(count):
                    t=time.perf_counter(); b=self.get(port,page); xs.append((time.perf_counter()-t)*1000)
                    assert b' 200 ' in b[:20]
                xs.sort(); out[page]=(xs[len(xs)//2],xs[round(0.95*(len(xs)-1))])
            return out
        finally:
            p.terminate(); p.wait()
class Rounds:
    def __init__(self): self.arms=[Arm(k,v) for k,v in arms.items()]; self.res={a.name:[] for a in self.arms}
    def quiet(self):
        for _ in range(60):
            if float(open('/proc/loadavg').read().split()[0])<0.9: return
            time.sleep(5)
    def go(self):
        for a in self.arms: a.run(29733,20)
        for r in range(6):
            k=r%len(self.arms); order=self.arms[k:]+self.arms[:k]
            for a in order:
                self.quiet(); load=open('/proc/loadavg').read().split()[0]
                out=a.run(29733,300); self.res[a.name].append({'load':load,**{p:{'median':m,'p95':q} for p,(m,q) in out.items()}})
                print(r,a.name,load,{p:round(m,3) for p,(m,q) in out.items()},flush=True)
        json.dump(self.res,open(W+'/result6.json','w'),indent=1)
        for k,v in self.res.items():
            for p in pages:
                m=[x[p]['median'] for x in v]; print(k,p,'medians',round(min(m),3),'to',round(max(m),3),'mean',round(statistics.mean(m),3))
Rounds().go()
