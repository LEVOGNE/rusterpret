import os,shutil,subprocess,sys,time,urllib.request,urllib.error
class Measure:
    BINARY=os.environ['TMPDIR']+'/wmut/target/debug/rusterpret'
    LIMIT=os.environ['TMPDIR']+'/h8/limit'
    def __init__(self,kind,port):
        self.kind,self.port=kind,port
        self.base=os.environ['TMPDIR']+'/h8/'+kind
    def project(self):
        folder=self.base+'/site'
        shutil.rmtree(folder,ignore_errors=True); os.makedirs(folder)
        if self.kind=='std':
            open(folder+'/index.rs','w').write('pub fn run() -> String {\n    format!("{}", 6 * 7)\n}\n')
        else:
            shutil.copytree(sys.argv[4],folder+'/dep')
            open(folder+'/Cargo.toml','w').write('[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nsmallvec = { path = "dep" }\n')
            open(folder+'/index.rs','w').write('pub fn run() -> String {\n    let v: smallvec::SmallVec<[u8; 4]> = smallvec::smallvec![1, 2, 3];\n    format!("{}", v.len())\n}\n')
        return folder
    def once(self,mib,cache):
        folder=self.project()
        if mib: open(self.LIMIT,'w').write(str(mib*1024))
        elif os.path.exists(self.LIMIT): os.remove(self.LIMIT)
        env=dict(os.environ,RUSTERPRET_CACHE=cache)
        log=open(self.base+'/server.log','w')
        began=time.time()
        child=subprocess.Popen([self.BINARY,'serve',folder,'--port',str(self.port)],env=env,stdout=log,stderr=subprocess.STDOUT)
        try:
            answer=None
            for _ in range(3000):
                if child.poll() is not None: answer=('ended',child.returncode,''); break
                try:
                    with urllib.request.urlopen(f'http://127.0.0.1:{self.port}/',timeout=900) as a: answer=(a.status,a.headers.get('X-Rusterpret-Error-Kind'),a.read().decode()[:400]); break
                except urllib.error.HTTPError as e: answer=(e.code,e.headers.get('X-Rusterpret-Error-Kind'),e.read().decode()[:1500]); break
                except OSError: time.sleep(0.2)
        finally:
            child.terminate(); child.wait()
            if os.path.exists(self.LIMIT): os.remove(self.LIMIT)
        took=time.time()-began
        tail=open(self.base+'/server.log').read()[-1200:]
        print(f'{self.kind} {mib} MiB: {answer[0]} {answer[1]} in {took:.1f} s\n  body: {answer[2]!r}\n  log: {tail!r}',flush=True)
        return answer[0]==200
    def cache(self,name):
        path=self.base+'/'+name
        shutil.rmtree(path,ignore_errors=True); os.makedirs(path); return path
    def run(self,values):
        os.makedirs(self.base,exist_ok=True)
        if self.kind=='std':
            for mib in values: self.once(mib,self.cache('cache'))
        else:
            warm=self.cache('warm'); self.once(0,warm)
            for mib in values:
                shutil.rmtree(self.base+'/site/target',ignore_errors=True)
                cold=self.base+'/cache'; shutil.rmtree(cold,ignore_errors=True); shutil.copytree(warm,cold,symlinks=True)
                self.once(mib,cold)
Measure(sys.argv[1],int(sys.argv[2])).run([int(v) for v in sys.argv[3].split(',')])
