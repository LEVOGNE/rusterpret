import os,subprocess as sp,time,json,re,urllib.request as u,urllib.error,hashlib
from pathlib import Path
R=Path(os.environ['R']); root=R/'w';root.mkdir(exist_ok=True)
prog=R/'build/release/rusterpret'
def put(p,t):
 p.parent.mkdir(parents=True,exist_ok=True);p.write_text(t)
def record(**v):
 with (R/'report/probes.jsonl').open('a') as f:print(json.dumps(v,ensure_ascii=False).replace(str(home),'<privates-cargo-home>').replace(str(site),'<projekt>').replace(str(R),'<lauf>'),file=f,flush=True)
def cargo(args):
 return sp.run(['cargo',*args],cwd=site,env=env,text=True,stdout=sp.PIPE,stderr=sp.PIPE)
def request(arg,api):
 url='http://127.0.0.1:21916'
 q=u.Request(url+'/.rusterpret/api/run',data=json.dumps({'page':'/','arguments':arg}).encode(),headers={'Authorization':'Bearer fixture-token','Content-Type':'application/json'}) if api else url+'/?'+urllib.parse.urlencode(arg)
 try:r=u.urlopen(q,timeout=180)
 except urllib.error.HTTPError as e:r=e
 with r:
  data=r.read().decode()
  if api:
   d=json.loads(data);return (d.get('status'),d.get('body'),d.get('error'))
  return r.status,data,None
for case in ['panic','bare','macho']:
 site=root/case/'site';home=root/case/'cargo'
 home.mkdir(parents=True,exist_ok=True)
 env=dict(os.environ,CARGO_HOME=str(home),CARGO_TARGET_DIR=str(root/case/'target'),RUSTERPRET_TOKEN='fixture-token',RUSTERPRET_CACHE=str(root/'cache'),DYLD_INSERT_LIBRARIES=str(R/'ports.dylib'))
 manifest='[package]\nname="sample"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n'
 if case=='panic':
  manifest+='[dependencies]\nlocallib={path="locallib"}\nsamplevendor="=0.1.0"\n'
  vendor=home/'vendor/samplevendor-0.1.0'
  put(home/'config.toml','[source.crates-io]\nreplace-with="fixed"\n[source.fixed]\ndirectory='+json.dumps(str(home/'vendor'))+'\n')
  for base,name in [(site/'locallib','locallib'),(vendor,'samplevendor')]:
   put(base/'Cargo.toml',f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2024"\n')
   put(base/'src/lib.rs','struct Custom;\npub fn fail(x:i32)->i32 {\n    match x {\n        0 => std::panic::panic_any(String::from("fixture")),\n        1 => std::panic::panic_any(7u8),\n        _ => std::panic::panic_any(Custom),\n    }\n}\n')
  put(vendor/'.cargo-checksum.json',json.dumps({'files':{n:hashlib.sha256((vendor/n).read_bytes()).hexdigest() for n in ('Cargo.toml','src/lib.rs')},'package':None}))
  page='pub fn run(x:i32)->i32 { if x<3 {locallib::fail(x)} else {samplevendor::fail(x-3)} }'
  main='fn main(){println!("{}", sample::run(std::env::args().nth(1).unwrap().parse().unwrap()));}'
  args=[{'x':i} for i in range(6)]
 else:
  section='.ctors' if case=='bare' else '__DATA,.ctors'
  page=f'#[used]\n#[unsafe(link_section = "{section}")]\nstatic VALUE: i32 = 200;\npub fn run()->i32 {{ VALUE }}'
  main='fn main(){println!("{}", sample::run());}';args=[{}]
 put(site/'Cargo.toml',manifest);put(site/'index.rs',page);put(site/'src/main.rs',main)
 assert cargo(['generate-lockfile','--offline']).returncode==0
 for arg in args:
  n=cargo(['run','--quiet','--offline','--locked','--',str(arg.get('x',0))]);record(case=case,mode='cargo',arg=arg,rc=n.returncode,out=n.stdout,err=n.stderr)
 for api in [False,True]:
  with (root/f'{case}-{api}.log').open('w+') as f:
   p=sp.Popen([prog,'serve','.','--port','21916',*(['--api'] if api else [])],cwd=site,env=env,stdout=f,stderr=sp.STDOUT)
   try:
    for _ in range(6000):
     if 'http://' in Path(f.name).read_text():break
     if p.poll() is not None:raise RuntimeError('server exited')
     time.sleep(.05)
    for arg in args:
     st,body,err=request(arg,api);record(case=case,mode='api' if api else 'plain',arg=arg,status=st,body=body,error=err)
   finally:p.terminate();p.wait()
