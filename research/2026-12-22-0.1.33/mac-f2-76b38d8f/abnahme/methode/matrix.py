from pathlib import Path
import subprocess as s, os, json, http.client, secrets
r=Path.cwd()
env=dict(os.environ,CARGO_HOME=str(r/'ch'),RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(r/'matrix-cache'))
for i,(first,last,lib) in enumerate([('second','first',False),('first','second',False),('second','first',True)]):
 site=r/'cases'/str(i)
 site.mkdir(parents=True)
 manifest='[package]\nname="twice"\nversion="0.1.0"\nedition="2024"\n'
 for b in (first,last):manifest+=f'[[bin]]\nname="{b}"\npath="shared.rs"\n'
 if lib:
  manifest+='[lib]\npath="shared.rs"\n[[bin]]\nname="observe"\npath="observe.rs"\n'
  (site/'observe.rs').write_text('fn main(){println!("{}",twice::run());}')
 (site/'Cargo.toml').write_text(manifest)
 (site/'shared.rs').write_text('pub struct Kept; pub fn run()->String { format!("{} {}",std::any::type_name::<Kept>(),module_path!()) } fn main(){println!("{}",run());}')
 def record(mode,status,output):
  print(json.dumps(dict(order=[first,last],lib=lib,mode=mode,status=status,output=output)),flush=True)
 for b in ([first,'observe'] if lib else [first]):
  p=s.run(['cargo','run','--offline','-q','--target-dir',str(r/'native-target'/str(i)),'--bin',b],cwd=site,env=env,capture_output=True,text=True)
  record('cargo --bin '+b,p.returncode,p.stdout.rstrip())
 for j in (0,1):
  port=20880+i*2+j
  with (r/'matrix-server.log').open('ab') as log:
   p=s.Popen([r/'fast/target/debug/rusterpret','serve',site,'--port',str(port)]+(['--api'] if j else []),env=dict(env,RUSTERPRET_TOKEN=secrets.token_urlsafe(32)),cwd=site,stdout=s.PIPE,stderr=log)
   try:
    for line in p.stdout:
     if line.startswith(b'http://'): break
    c=http.client.HTTPConnection('127.0.0.1',port,timeout=120)
    c.request('GET','/shared'); q=c.getresponse(); record('api' if j else 'plain',q.status,q.read().decode()); c.close()
   finally:p.terminate();p.wait(20)
