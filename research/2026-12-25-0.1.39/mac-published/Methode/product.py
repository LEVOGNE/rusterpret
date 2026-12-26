import os,pathlib as pl,subprocess as sp,time,tempfile,sys,json,urllib.request,signal
d=pl.Path.cwd()
def probe(name,route,cache,port,cwd,values):
 cwd.mkdir(exist_ok=True,parents=True)
 cache.mkdir(exist_ok=True)
 empty=not any(cache.iterdir())
 env=dict(os.environ,PWD=str(cwd),CARGO_HOME=str(d/route),RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(cache))
 (cwd/'Cargo.toml').write_text('[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n[[bin]]\nname="probe"\npath="main.rs"\n')
 (cwd/'main.rs').write_text('include!("index.rs"); fn main(){print!("{}", run());}')
 def put(v):(cwd/'index.rs').write_text('pub fn run() -> String { '+v+'.to_string() }')
 put(values[0])
 cmd=[d/route/'bin/rusterpret','serve','.','--port',str(port)]
 t=time.monotonic(); p=sp.Popen(cmd,cwd=cwd,env=env,stdout=sp.PIPE,stderr=sp.STDOUT,start_new_session=True)
 try:
  for line in iter(p.stdout.readline,b''):
   if f'http://127.0.0.1:{port}'.encode() in line:break
  else:raise RuntimeError('Adresse fehlt')
  address=time.monotonic()-t
  for i,v in enumerate(values):
   if i:put(v)
   with urllib.request.urlopen(f'http://127.0.0.1:{port}/',timeout=120) as r: body=r.read(); status=r.status
   until=time.monotonic()-t
   native=sp.run(['cargo','run','--quiet','--offline','--target-dir',str(d/('native-'+name))],env=env,cwd=cwd,stdout=sp.PIPE,check=True)
   print(json.dumps(dict(name=name,pid=p.pid,port=port,cwd=str(cwd),canonical=str(cwd.resolve()),initial_empty=empty,cache=str(cache),status=status,body=body.decode(),native=native.stdout.decode(),address_seconds=address,body_seconds=until,source=(cwd/'index.rs').read_text())),flush=True)
   assert p.poll() is None and status==200 and body==native.stdout
   if 'option_env!' in v:assert body.decode()==str(cwd)
 finally:
  if p.poll() is None:os.killpg(p.pid,signal.SIGTERM)
  p.wait(timeout=10)
probe('reload','two',d/'empty-cache',23416,d/'cold-site',['"Erste Seite"','"Geänderte Seite"'])
for ver in ['38','39']:
 if ver=='39':
  with (d/'raw/upd39').open('w') as f: sp.run(['cargo','install','rusterpret@0.1.39','--locked'],env=dict(os.environ,CARGO_HOME=str(d/'upd')),stdout=f,stderr=sp.STDOUT,check=True)
 print(sp.check_output([d/'upd/bin/rusterpret','--version']).decode().strip(),flush=True)
 probe('update'+ver,'upd',d/'update-cache',23415,d/'update-site',['"Update"'])
 print(sorted(str(x.relative_to(d)) for x in (d/'update-cache').rglob('ready')),flush=True)
