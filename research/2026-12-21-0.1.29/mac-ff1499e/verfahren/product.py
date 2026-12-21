from pathlib import Path
import os,json,subprocess as sp,hashlib,time,http.client,shutil,tempfile
r=Path(os.environ['R']); dest=r/'product';dest.mkdir(exist_ok=True)
site=r/'fixture'; vendor=r/'own-vendor'; tool=sp.check_output(['rustc','--print','sysroot'],text=True,cwd=r).strip()
alias=str(r/'tc-alias'); report=r/'out/product.jsonl'
def row(**kw):
 with report.open('a') as f: print(json.dumps(kw,ensure_ascii=False),file=f)
def put(p,b):
 p.parent.mkdir(parents=True,exist_ok=True);p.write_text(b)
def crate(ver,value):
 d=vendor/('rr-piece-'+ver);files={'Cargo.toml':f'[package]\nname="rr-piece"\nversion="{ver}"\nedition="2021"\n','src/lib.rs':f'pub fn value()->i32 {{ {value} }}\n'}
 for k,v in files.items():put(d/k,v)
 put(d/'.cargo-checksum.json',json.dumps({'files':{k:hashlib.sha256(v.encode()).hexdigest() for k,v in files.items()},'package':None}))
def manifest(ver):put(site/'Cargo.toml','[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n[dependencies]\nlocal={path="local"}\nrr-piece="='+ver+'"\n')
pages={'plain':'pub fn run() -> i32 { 40 }','literal':'pub fn run()->String { const S:&str="<toolchain>/literal"; S.to_owned() }','printed':'pub fn run()->i32 { println!("<toolchain>/printed"); 7 }','panic':'pub fn run()->i32 { panic!("ordinary panic") }','core':'pub fn run(x:usize)->usize { Vec::<u64>::with_capacity(usize::MAX-x).len() }','typed':'pub fn run()->i32 { Some(3).map(|x|x+1).unwrap_or("wrong") }'}
def setup(api):
 if site.exists():shutil.rmtree(site)
 site.mkdir()
 for k,v in pages.items():put(site/(k+'.rs'),v+'\n')
 if api:
  put(site/'index.rs',pages['plain']+'\n');return
 manifest('0.1.0');put(site/'index.rs','pub fn run()->i32 { local::value()+rr_piece::value() }\n');put(site/'local/Cargo.toml','[package]\nname="local"\nversion="0.1.0"\nedition="2021"\n');put(site/'local/src/lib.rs','pub fn value()->i32 { 1 }\n')
 mods=''.join(f'#[path="../{k}.rs"] mod {k};\n' for k in pages if k!='typed')
 arms=''.join(f'"{k}"=>print!("{{}}",{k}::run('+('1' if k=='core' else '')+')),' for k in pages if k!='typed')
 put(site/'src/main.rs',mods+'fn main(){ match std::env::args().nth(1).unwrap().as_str(){'+arms+'_=>print!("{}",probe::run())} }\n')
crate('0.1.0',20);crate('0.1.1',30)
def run(label,binary,api,cache):
 setup(api); folder=dest/label;folder.mkdir(); owner='ref' if label=='ref' else 'cand'
 env=dict(os.environ,CARGO_HOME=str(r/(owner+'-cargo')),CARGO_TARGET_DIR=str(r/(label+'-native')),TMPDIR=str(r/(owner+'-tmp')),RUSTERPRET_CACHE=cache,RUSTERPRET_TOKEN='local-fixture',DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUST_BACKTRACE='0')
 if not api:
  put(Path(env['CARGO_HOME'])/'config.toml',f'[source.crates-io]\nreplace-with="v"\n[source.v]\ndirectory={json.dumps(str(vendor))}\n')
 def cargo(args):
  return sp.run(['cargo',*args],cwd=site,env=env,capture_output=True,timeout=100)
 def lock():
  x=cargo(['generate-lockfile','--offline']);assert x.returncode==0,x.stderr
 if not api:lock()
 port=27096;log=folder/'server'
 with log.open('wb') as f:
  p=sp.Popen([binary,'serve',site,'--port',str(port)]+(['--api'] if api else []),env=env,stdout=f,stderr=sp.STDOUT,cwd=r)
  try:
   for _ in range(1200):
    if p.poll() is not None:raise RuntimeError('server ended')
    if f'127.0.0.1:{port}'.encode() in log.read_bytes():break
    time.sleep(.1)
   else:raise TimeoutError()
   def get(name,route,post=False):
    c=http.client.HTTPConnection('127.0.0.1',port,timeout=100)
    try:
     c.request('POST' if post else 'GET',route,b'{"limit":1000}' if post else None,{'Authorization':'Bearer local-fixture','Content-Type':'application/json'} if post else {})
     res=c.getresponse();b=res.read();(folder/(name+'.body')).write_bytes(b);row(label=label,case=name,pid=p.pid,port=port,status=res.status,bytes=len(b),sha256=hashlib.sha256(b).hexdigest());return b
    finally:c.close()
   for k in (['plain','literal','printed','panic','core','typed','log'] if api else ['plain','literal','printed','panic','core','initial','page-reload','local-reload','crate-reload']):
    if k=='page-reload':put(site/'index.rs','pub fn run()->i32 { 1+local::value()+rr_piece::value() }\n')
    if k=='local-reload':put(site/'local/src/lib.rs','pub fn value()->i32 { 2 }\n')
    if k=='crate-reload':manifest('0.1.1');lock()
    path='/'+k if k in pages else '/'
    if k=='log':path='/.rusterpret/api/log'
    b=get(k,path+('?x=1' if k=='core' else ''),k=='log')
    if not api:
     x=cargo(['run','--quiet','--offline','--locked','--',k])
     for suf,val in [('stdout',x.stdout),('stderr',x.stderr)]: (folder/(k+'.'+suf)).write_bytes(val)
     row(label=label,case=k,cargo_exit=x.returncode,cargo_stdout_equal=(x.stdout==b),printed_line_plus_body_equal=(x.stdout==b'<toolchain>/printed\n'+b) if k=='printed' else None)
   assert p.poll() is None
  finally:
   if p.poll() is None:p.terminate()
   p.wait(timeout=20)
 if api:
  pre={'sysroot':tool,'canonical':str(Path(tool).resolve()),'alias':alias,'tmp':'/tmp/'+Path(cache).name,'private-tmp':'/private/tmp/'+Path(cache).name}
  for file in sorted(Path(cache).rglob('*')):
   rel=file.relative_to(cache)
   if not file.is_file() or not rel.parts[0].endswith('-placed'):continue
   b=file.read_bytes(); row(label=label,artifact=str(rel),size=len(b),sha256=hashlib.sha256(b).hexdigest(),hits={k:b.count(v.encode()) for k,v in pre.items()},placeholder=b.count(b'<toolchain>/'))
  for f in folder.iterdir():
   b=f.read_bytes();row(label=label,output=f.name,tool_hits={k:b.count(v.encode()) for k,v in list(pre.items())[:3]},placeholder=b.count(b'<toolchain>/'),source_line=b'pub const fn unwrap_or(self, default: T) -> T' in b)
if __name__=='__main__':
 for label in ['ref','candidate','tmp','private-tmp']:
  api=label in ['tmp','private-tmp'];owner='ref' if label=='ref' else 'cand'
  if api:
   path=Path(tempfile.mkdtemp(prefix='rr29-'+label+'-',dir='/tmp'));cache=str(path if label=='tmp' else path.resolve())
  else:cache=str(r/(owner+'-cache'))
  binary=r/('install/bin/rusterpret' if label=='ref' else 'cand-target/release/rusterpret')
  run(label,binary,api,cache)
