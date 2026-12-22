from pathlib import Path
import os,subprocess as sp,time,http.client,json,socket
r=Path(os.environ['R']); cache=r/'libcache'; pages=r/'pages'
def retrieve(path,port):
 c=http.client.HTTPConnection('127.0.0.1',port,timeout=60)
 try:
  c.request('GET',path); res=c.getresponse();return res.status,res.read().decode()
 finally:c.close()
sysroot=sp.check_output(['rustc','--print','sysroot'],text=True).strip()
def dirs(): return sorted(p.name for p in cache.iterdir() if p.is_dir())
assert not dirs()
(pages/'index.rs').write_text('pub fn run()->i32{41}')
(pages/'panic.rs').write_text('pub fn run(x: usize)->usize {Vec::<u64>::with_capacity(usize::MAX - x).len()}')
for api,port in [(False,25116),(True,25117)]:
 env={k:v for k,v in os.environ.items() if not k.startswith('CARGO_') or k=='CARGO_HOME'}
 env.update(RUSTERPRET_CACHE=str(cache))
 before=dirs();start=time.monotonic(); log=(r/f'server-{api}.log').open('w')
 p=sp.Popen([r/'install/bin/rusterpret','serve',pages,'--port',str(port)]+(['--api'] if api else []),env=env,stdout=log,stderr=log)
 try:
  while True:
   assert p.poll() is None and time.monotonic()-start<180
   try:socket.create_connection(('127.0.0.1',port),.1).close();break
   except OSError:time.sleep(.01)
  ready=time.monotonic()-start
  listener=sp.check_output(['lsof','-nP','-a','-p',str(p.pid),'-iTCP','-sTCP:LISTEN'],text=True)
  assert f'127.0.0.1:{port} (LISTEN)' in listener
  status,body=retrieve('/',port); first=time.monotonic()-start
  assert (status,body.strip())==(200,'42' if api else '41')
  if not api:(pages/'index.rs').write_text('pub fn run()->i32{42}')
  second=retrieve('/',port);assert second[0]==200 and second[1].strip()=='42'
  err,msg=retrieve('/panic?x=0',port)
  data=dict(api=api,pid=p.pid,port=port,before=before,after=dirs(),listen=listener,ready=ready,first_complete=first,first=[status,body],second=second,error=err,panic=msg.replace(sysroot,'[Toolchainpfad]'),real=sysroot+'/' in msg,placeholder='<toolchain>/' in msg)
  (r/'out'/f'probe-{api}.json').write_text(json.dumps(data,indent=2))
  assert err==500 and 'capacity overflow' in msg and (sysroot+'/' if not api else '<toolchain>/') in msg
 finally:p.terminate();p.wait(timeout=20);log.close()
