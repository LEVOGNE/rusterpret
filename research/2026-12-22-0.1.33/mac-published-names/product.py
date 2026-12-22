from pathlib import Path
import subprocess as s,os,time,http.client,secrets
r=Path.cwd(); site=r/'product';site.mkdir(exist_ok=True); env=dict(os.environ,RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(r/'product-cache'),RUSTERPRET_TOKEN=secrets.token_hex(24))
def write(path,txt):
 p=site/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(txt)
def pkg(name):return f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n'
body='pub struct Kept; pub fn run() -> String { format!("{} {} v1", std::any::type_name::<Kept>(), module_path!()) }\n'
main='fn main(){ println!("{}", run()); }\n'
files={'src/main.rs':('hyphen-pack','hyphen_pack'),'member/src/main.rs':('workspace-member','workspace_member'),'dual/shared.rs':('z-first','z_first'),'overlap/shared.rs':('through','named_lib'),'loose.rs':(None,'rusterpret_source')}
write('Cargo.toml',pkg('hyphen-pack')+'[workspace]\nmembers=["member","dual","overlap"]\n')
write('member/Cargo.toml',pkg('workspace-member'))
write('dual/Cargo.toml',pkg('dual')+'[[bin]]\nname="z-first"\npath="shared.rs"\n[[bin]]\nname="a-second"\npath="shared.rs"\n')
write('overlap/Cargo.toml',pkg('overlap')+'[lib]\nname="named_lib"\npath="shared.rs"\n[[bin]]\nname="same-bin"\npath="shared.rs"\n[[bin]]\nname="through"\npath="through.rs"\n')
write('overlap/through.rs','fn main(){ println!("{}", named_lib::run()); }')
for path in files:write(path,body+main)
s.run(['cargo','generate-lockfile','--offline'],env=env,cwd=site,check=True)
log=(r/'out/product-rest.tsv').open('w',1);print('Modus\tPID\tPfad\tHTTP\tAntwort\tReferenzziel\tReferenz\tCargo-Exit',file=log)
for api,port in [(False,23336),(True,23337)]:
 write('src/main.rs',body+main);write('member/src/main.rs',body+main)
 p=s.Popen([r/'install/bin/rusterpret',site,'--port',str(port)]+(['--api'] if api else []),env=env,stdout=s.DEVNULL,stderr=s.DEVNULL)
 try:
  seq=list(files.items()) if api else list(files.items())[1:]
  reloadpath='src/main.rs' if api else 'member/src/main.rs'
  for path,(target,name) in [*seq,(reloadpath,files[reloadpath])]:
   ver='v2' if path==reloadpath and locals().get('prev')=='loose.rs' else 'v1'
   if ver=='v2':write(path,(body+main).replace('v1','v2'))
   expected=name+'::Kept '+name+' '+ver
   if target:
    native=s.run(['cargo','run','--quiet','--locked','--offline','--target-dir',str(r/'native-target'),'-p',{'workspace-member':'workspace-member','z-first':'dual','through':'overlap','hyphen-pack':'hyphen-pack'}[target],'--bin',target],capture_output=True,env=env,cwd=site,text=True); ref=native.stdout.strip();rc=native.returncode
   else:ref='kein Cargo-Ziel';rc='–'
   for i in range(150):
    assert p.poll() is None
    c=http.client.HTTPConnection('127.0.0.1',port,timeout=100)
    try:c.request('GET','/'+path[:-3]);res=c.getresponse(); val=res.read().decode();break
    except ConnectionRefusedError:time.sleep(.1)
    finally:c.close()
   print(api,p.pid,path,res.status,val,target or '–',ref,rc,sep='\t',file=log)
   assert res.status==200 and val==expected and (not target or (rc==0 and val==ref))
   prev=path
 finally:p.terminate();p.wait(timeout=20)
