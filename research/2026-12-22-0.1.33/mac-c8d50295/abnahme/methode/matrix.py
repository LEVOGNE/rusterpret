from pathlib import Path
import os,json,time,subprocess as sp,http.client,contextlib,secrets
r=Path.cwd()
base=r/'cases'; base.mkdir(exist_ok=True)
env=dict(os.environ,RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(r/'matrix-cache'),CARGO_NET_OFFLINE='true')
body='''pub struct Kept;
pub fn run(x:i32)->String {
 let name=std::any::type_name::<Kept>();
 if x==1 { panic!("{} gave up",name); }
 format!("{} {} {:?}",name,module_path!(),std::any::type_name::<Option<Kept>>())
}
'''
def main(expr):return 'fn main(){println!("{}",'+expr+'(std::env::args().nth(1).unwrap().parse().unwrap()));}\n'
def put(p,t):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(t)
def cargo(site,*args):
 return sp.run(['cargo',*args],cwd=site,env=env,capture_output=True,text=True,timeout=60)
def emit(**row):
 with (r/'out/matrix.jsonl').open('a') as f:print(json.dumps(row,ensure_ascii=False),file=f)
for case,path,bins,extra in [
 ('lib','src/lib.rs',['observe'],''),('main','src/main.rs',['my-pack'],''),('flat','src/bin/x.rs',['x'],''),('deep','src/bin/x/main.rs',['x'],''),('explicit','other/tool.rs',['named-bin'],'[[bin]]\nname="named-bin"\npath="other/tool.rs"'),('libname','src/lib.rs',['observe'],'[lib]\nname="other_lib"'),('workspace','src/main.rs',['my-pack'],''),('shared','shared.rs',['second','first'],'[[bin]]\nname="second"\npath="shared.rs"\n[[bin]]\nname="first"\npath="shared.rs"'),('module','src/foo.rs',['observe'],'')]:
 site=base/case
 if case=='workspace':
  put(site/'Cargo.toml','[workspace]\nmembers=["member"]\nresolver="3"\n')
  site=site/'member'
 manifest='[package]\nname="my-pack"\nversion="0.1.0"\nedition="2024"\n'+extra+'\n'
 put(site/'Cargo.toml',manifest)
 lib=case in ('lib','libname','module')
 put(site/path,body+('' if lib else main('run')))
 if lib:
  if case=='module':put(site/'src/lib.rs','pub mod foo;\n')
  expr={'module':'my_pack::foo','lib':'my_pack','libname':'other_lib'}[case]+'::run'
  put(site/'src/bin/observe.rs',main(expr))
 assert cargo(site,'generate-lockfile','--offline').returncode==0
 for b in ([] if case=='lib' and (r/'out/matrix.jsonl').exists() else bins):
  for x in [0,1]:
   args=['run','--locked','--offline','-q','--target-dir',str(r/'native-target'/case)]
   if case!='main':args+=['--bin',b]
   p=cargo(site,*args,'--',str(x))
   emit(case=case,mode='cargo',binary=b,x=x,rc=p.returncode,stdout=p.stdout,stderr=p.stderr)
 for api in [False,True]:
  port=26897
  with (r/'matrix-server.log').open('ab') as log:
   proc=sp.Popen([r/'src/target/debug/rusterpret','serve',site,'--port',str(port)]+(['--api'] if api else []),cwd=site,env=dict(env,RUSTERPRET_TOKEN=[entfernt],stdout=sp.PIPE,stderr=log)
   try:
    while True:
     line=proc.stdout.readline();assert line,case
     if line.startswith(b'http://'):break
    def get(x,phase='initial'):
     c=http.client.HTTPConnection('127.0.0.1',port,timeout=80);c.request('GET','/'+path[:-3]+'?x='+str(x));q=c.getresponse();s=q.read().decode();c.close()
     emit(case=case,phase=phase,mode='api' if api else 'plain',pid=proc.pid,x=x,status=q.status,body=s)
    for x in [0,1]:get(x)
    if case=='explicit':
     put(site/'Cargo.toml',manifest.replace('path="other/tool.rs"','path="other/next.rs"'))
     put(site/'other/next.rs',body+main('run'))
     get(0,'removed')
     put(site/'Cargo.toml',manifest);get(0,'restored')
   finally:
    if proc.poll() is None:proc.terminate()
    proc.wait(15)
