import json,subprocess,sys,time,urllib.request,os,re
class Probe:
    def __init__(self,binary,port):
        self.port=port
        env=dict(os.environ,TMPDIR=os.getcwd())
        self.log=open('server.log','w')
        self.child=subprocess.Popen([binary,'playground','--port',str(port)],env=env,stdout=self.log,stderr=subprocess.STDOUT)
    def post(self,path,token,body):
        r=urllib.request.Request(f'http://127.0.0.1:{self.port}{path}',data=body.encode(),method='POST',headers={'Content-Type':'application/json',**({'Authorization':'Bearer '+token} if token else {})})
        try:
            with urllib.request.urlopen(r,timeout=300) as a: return a.status,a.read().decode()
        except urllib.error.HTTPError as e: return e.code,e.read().decode()
    def run(self):
        for _ in range(100):
            try: s,b=self.post('/.rusterpret/playground/session','',''); break
            except OSError: time.sleep(0.3)
        print(s,b); d=json.loads(b)
        page='''pub fn run() -> String {
    format!("cwd={:?}\\nfile={}\\ncanon={:?}\\nabs={:?}", std::env::current_dir(), file!(), std::fs::canonicalize("."), std::path::absolute("index.rs"))
}
'''
        print(self.post('/.rusterpret/api/write',d['session'],json.dumps({'file':'index.rs','content':page})))
        print(self.post('/.rusterpret/api/about',d['session'],'{}'))
        print(self.post('/.rusterpret/api/run',d['session'],'{"page":"/"}'))
        bad=page.replace('pub fn run() -> String','pub fn run() -> u8')
        self.post('/.rusterpret/api/write',d['session'],json.dumps({'file':'index.rs','content':bad}))
        print(self.post('/.rusterpret/api/describe',d['session'],'{"page":"/"}'))
        self.child.terminate(); self.child.wait()
Probe(sys.argv[1],int(sys.argv[2])).run()
