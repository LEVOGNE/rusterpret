import os,subprocess as sp,time,secrets,http.client,pathlib,re,hashlib,json
d=pathlib.Path.cwd(); b=d/'install/bin/rusterpret';site=d/'site';site.mkdir(); page=site/'index.rs'; e=d/'evidence'; cache=d/'product-cache';cache.mkdir(mode=0o700)
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(d/'ports.dylib'),RUSTERPRET_TOKEN=secrets.token_hex(24),RUSTERPRET_CACHE=str(cache))
def run(arg):
 page.write_text('pub fn run() -> i32 { 35 }\n');p=sp.Popen([b,'serve','--api',site,'--port',str(arg)],env=env,stdout=sp.DEVNULL,stderr=sp.DEVNULL)
 try:
  for i in range(1200):
   assert p.poll() is None
   match=re.search(rf'^{p.pid} requested={arg} actual=(\d+) result=0$',(e/'binds.log').read_text(),re.M)
   if match: break
   time.sleep(.05)
  assert match
  port=int(match[1]);assert 26400<=port<=26419 and (not arg or port==arg)
  for n in [35,36]:
   if n==36:page.write_text('pub fn run() -> i32 { 36 }\n')
   c=http.client.HTTPConnection('127.0.0.1',port,timeout=120);c.request('GET','/');r=c.getresponse();body=r.read();c.close()
   print('serve --api <Ordner> --port',arg,'pid',p.pid,'GET /',port,r.status,body,flush=True)
   assert p.poll() is None and (r.status,body)==(200,str(n).encode())
 finally:
  if p.poll() is None:p.terminate()
  p.wait(timeout=20)
run(26417)
run(0)
cache=d/'prune-cache';cache.mkdir(mode=0o700); env['RUSTERPRET_CACHE']=str(cache)
old=cache/'0.1.34-2-nightly-2026-11-14-aarch64-apple-darwin'
own=cache/old.name.replace('0.1.34','0.1.35')
for folder in [old,own]:
 (folder/'library').mkdir(parents=True)
 for name,data in [('ready',b''),('lock',b''),('library/libfixture.rlib',b'!<arch>\nprivate fixture\n')]: (folder/name).write_bytes(data)
(cache/'behalten.txt').write_text('Kontrolle')
def ident(p):return (p.stat().st_dev,p.stat().st_ino)
ids={p:ident(p) for p in (cache,old,own)}
def snap():
 return {str(p.relative_to(cache)):[p.stat().st_mtime_ns, None if p.is_dir() else [p.stat().st_size,hashlib.sha256(p.read_bytes()).hexdigest()]] for p in [cache,*sorted(cache.rglob('*'))]}
states=[snap()]
for args in [[],['prune','--dry-run'],['prune','--all','--dry-run'],['prune','--all']]:
 assert cache.parent==d and old.parent==cache and all(p.resolve()==p and ident(p)==i for p,i in ids.items()) and not any(p.is_symlink() for p in cache.rglob('*'))
 out=sp.check_output([b,'cache',*args],env=env,text=True);print(out.replace(str(cache),'<privater Cache>'),flush=True)
 states.append(snap())
 if args!=['prune','--all']: assert states[-1]==states[0]
 else: assert not old.exists() and {k:v for k,v in states[0].items() if k!='.' and k.split('/')[0]!=old.name}=={k:v for k,v in states[-1].items() if k!='.'}
(e/'cache-inventare.json').write_text(json.dumps(states,indent=2))
