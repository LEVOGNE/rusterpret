from product import *
src='pub fn run(x: usize) -> usize { (0..5).step_by(x).count() }\n'
work=r/'step-fixture';work.mkdir()
put(work/'Cargo.toml','[package]\nname="stepfixture"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n')
put(work/'index.rs',src);put(work/'src/main.rs','fn main(){print!("{}",stepfixture::run(0));}\n')
d=dest/'std-core';d.mkdir()
for args in [['generate-lockfile','--offline'],['run','--locked','--offline','--quiet']]:
 x=sp.run(['cargo',*args],cwd=work,capture_output=True,env=dict(os.environ,CARGO_TARGET_DIR=str(r/'step-native')))
(d/'cargo.stderr').write_bytes(x.stderr);row(label='std-core',cargo_exit=x.returncode)
for label in ['ref','candidate','api']:
 owner='ref' if label=='ref' else 'cand'
 binary=r/('install/bin/rusterpret' if label=='ref' else 'cand-target/release/rusterpret')
 env=dict(os.environ,CARGO_HOME=str(r/(owner+'-cargo')),RUSTERPRET_CACHE=str(r/(owner+'-cache')),TMPDIR=str(r/(owner+'-tmp')),RUSTERPRET_TOKEN='local-fixture',DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'))
 port=27095;log=d/(label+'.server')
 with log.open('wb') as f:
  p=sp.Popen([binary,'serve',work,'--port',str(port)]+(['--api'] if label=='api' else []),env=env,stdout=f,stderr=sp.STDOUT,cwd=r)
  try:
   for _ in range(1200):
    if p.poll() is not None:raise RuntimeError('server ended')
    if f'127.0.0.1:{port}'.encode() in log.read_bytes():break
    time.sleep(.1)
   else:raise TimeoutError()
   c=http.client.HTTPConnection('127.0.0.1',port,timeout=100);c.request('GET','/?x=0');res=c.getresponse();b=res.read();c.close();(d/(label+'.body')).write_bytes(b);row(label='std-core',mode=label,status=res.status,pid=p.pid,canonical_hits=b.count(tool.encode()),placeholder=b.count(b'<toolchain>/'),core=b'/library/core/src/' in b)
  finally:
   if p.poll() is None:p.terminate()
   p.wait(timeout=20)
pages['core']=src.replace('step_by(x)', 'step_by(x-1)')
run('alias',r/'alias-target/release/rusterpret',True,tempfile.mkdtemp(prefix='rr29-alias-',dir='/tmp'))
