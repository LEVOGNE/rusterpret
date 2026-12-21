from pathlib import Path
import os,subprocess as sp,time,http.client,json
r=Path(os.environ['R']); d=r/'logs'
for api in (False,True):
 base=r/f'product-{api}'; site=base/'page'; (site/'own/src').mkdir(parents=True); (site/'src').mkdir()
 (site/'Cargo.toml').write_text('[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n[dependencies]\nown={path="own"}\n')
 (site/'own/Cargo.toml').write_text('[package]\nname="own"\nversion="0.1.0"\nedition="2024"\n')
 page=site/'index.rs'; page.write_text('pub fn run()->i32 { own::value() }\n'); lib=site/'own/src/lib.rs'; lib.write_text('pub fn value()->i32 { 41 }\n'); (site/'src/main.rs').write_text('fn main(){println!("{}",probe::run())}\n')
 port=28076+int(api); env=dict(os.environ,CARGO_TARGET_DIR=str(base/'native'),RUSTERPRET_TOKEN='functional-test')
 with (d/f'product-{api}.log').open('w') as f:
  p=sp.Popen([r/'install/bin/rusterpret','serve',site,'--port',str(port)]+(['--api'] if api else []),env=env,stdout=f,stderr=sp.STDOUT)
  try:
   for _ in range(600):
    if p.poll() is not None:raise RuntimeError('server ended')
    if f'127.0.0.1:{port}' in (d/f'product-{api}.log').read_text():break
    time.sleep(.1)
   for step,expected in enumerate([41,42,43]):
    if step==1:page.write_text('pub fn run()->i32 { own::value()+1 }\n')
    if step==2:lib.write_text('pub fn value()->i32 { 42 }\n')
    native=sp.check_output(['cargo','run','--offline','-q'],env=env,cwd=site,text=True).strip()
    c=http.client.HTTPConnection('127.0.0.1',port,timeout=60);c.request('GET','/'); resp=c.getresponse(); body=resp.read().decode().strip(); c.close()
    print(json.dumps(dict(api=api,pid=p.pid,port=port,step=step,cargo=native,http=resp.status,body=body)),flush=True)
    assert p.poll() is None and resp.status==200 and body==native==str(expected)
  finally:p.terminate();p.wait(timeout=15)
