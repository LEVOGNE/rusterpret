from pathlib import Path
import os,subprocess as sp,time,fcntl,select,http.client,contextlib,sys,secrets,json,socket
r=Path.cwd(); o=r/'out'; token=[entfernt] clock=time.monotonic
@contextlib.contextmanager
def server(label,case,port,api=False,limit=120):
 root=r/case; site=root/'site'; site.mkdir(parents=True,exist_ok=True); (site/'index.rs').write_text('pub fn run()->i32 {42}\n'); (root/'home').mkdir(exist_ok=True)
 env=dict(os.environ,HOME=str(root/'home'),CARGO_HOME=str(root/'cargo'),RUSTUP_HOME=str(Path.home()/'.rustup'),RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_TOKEN=[entfernt],RUSTERPRET_CACHE=str(root/'cache'),DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'))
 with (o/(label+'.operator')).open('wb') as f:
  t=clock()
  p=sp.Popen([r/'src/target/debug/rusterpret','serve',site,'--port',str(port),'--cargo-limit',str(limit),*(['--api'] if api else [])],cwd=root,stdout=f,stderr=f,env=env)
  try: yield p,port,t
  finally:
   p.terminate()
   try:p.wait(6)
   except sp.TimeoutExpired:p.kill();p.wait()
def bound(s):
 p,port,t=s
 while clock()-t<125 and p.poll() is None:
  try:
   with socket.create_connection(('127.0.0.1',port),.15):pass
   print('bind',p.pid,port,round(clock()-t,3));return
  except OSError:time.sleep(.02)
 raise ValueError('bind '+str(p.poll()))
def ask(s,api=False):
 p,port,_=s;t=clock(); conn=http.client.HTTPConnection('127.0.0.1',port,timeout=125)
 if api:conn.request('POST','/.rusterpret/api/run',body='{"page":"/","arguments":{}}',headers={'Authorization':'Bearer [entfernt],'Content-Type':'application/json'})
 else:conn.request('GET','/')
 resp=conn.getresponse(); body=resp.read().decode();conn.close()
 print('reply',p.pid,port,round(clock()-t,3),resp.status,resp.getheader('x-rusterpret-error'),repr(body[:2000]),'private_path',str(r) in body or str(Path.home()) in body);return resp.status,body
for mix in [False,True]:
 case='mixed' if mix else 'same'
 with server(case+'-1',case,22292) as x,server(case+'-2',case,22293,mix) as y:
  bound(x);bound(y); print(case,ask(x),ask(y))
 logs=''.join((o/(case+k+'.operator')).read_text() for k in ['-1','-2'])
 print(case,'prepare',logs.count('preparing the standard library for interpretation'),'wait',logs.count('waiting for another process that prepares the standard library'),sorted(p.name for p in (r/case/'cache').iterdir()))
for api in [False,True]:
 case='lock'+str(api); d=r/case/'cache'/('0.1.32-2-nightly-2026-11-14-aarch64-apple-darwin'+('-placed' if api else ''));d.mkdir(parents=True)
 with sp.Popen([sys.executable,'-c','import sys,fcntl,select; f=open(sys.argv[1],"w");fcntl.flock(f,fcntl.LOCK_EX);print("ready",flush=True);select.select([sys.stdin],[],[],45)',str(d/'lock')],stdin=sp.PIPE,stdout=sp.PIPE) as lock:
  assert lock.stdout.readline()==b'ready\n'
  with server(case,case,22294,api,3) as s:
   bound(s);ask(s)
   if api:ask(s,True)
   lock.stdin.close();lock.wait()
   for i in range(3):
    status,body=ask(s)
    if status==200:break
   if status!=200:
    with server(case+'-prepare',case,22295,api) as aux: bound(aux);ask(aux);ask(s)
