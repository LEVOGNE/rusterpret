from run import *
import socket,signal,urllib.request,selectors
h=p/'upgrade'; cache=p/'shared-cache'; port=26900
env=dict(os.environ,CARGO_HOME=str(p/'seed'),CARGO_NET_OFFLINE='true',CARGO_TARGET_DIR=str(p/'upgrade-build'),RUSTUP_HOME=str(p/'ru'),RUSTUP_TOOLCHAIN=tool,RUSTERPRET_CACHE=str(cache))
def ports():
 for n in range(26900,26920):
  with socket.socket() as sock:
   sock.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1); sock.bind(('127.0.0.1',n))
def run(a,**kw):
 return s.check_output(a,env=env,**kw)
page=p/'site/page.rs'; page.parent.mkdir(exist_ok=True)
native=p/'native'; (native/'src').mkdir(parents=True,exist_ok=True)
(native/'Cargo.toml').write_text('[package]\nname="reference"\nversion="0.1.0"\nedition="2024"\n')
def source(v):
 page.write_text(f'pub fn run() -> i32 {{ {v} }}\n')
 (native/'src/main.rs').write_bytes(page.read_bytes()+b'fn main(){print!("{}",run());}')
 return run(['cargo','run','--quiet'],cwd=native)
def serve(label,cold,edit):
 ref=source(42); path=p/(label+'.server'); log=path.open('wb')
 empty=not cache.exists() or not list(cache.iterdir()); assert not cold or empty
 t=time.monotonic(); proc=s.Popen([h/'bin/rusterpret','serve',page,'--port',str(port)],env=env,start_new_session=True,stdout=log,stderr=log)
 try:
  while f'http://127.0.0.1:{port}/'.encode() not in path.read_bytes():
   assert time.monotonic()-t<150 and proc.poll() is None,path.read_bytes(); time.sleep(.002)
  addr=(time.monotonic()-t)*1000
  for i in range(1+edit):
   if i: ref=source(73)
   with urllib.request.urlopen(f'http://127.0.0.1:{port}/',timeout=120) as res: body=res.read(); status=res.status
   full=(time.monotonic()-t)*1000
   assert body==ref and status==200 and proc.poll() is None,(body,ref)
   listener=run(['lsof','-nP','-a','-p',str(proc.pid),'-iTCP','-sTCP:LISTEN','-Fn']).decode().splitlines(); assert listener[-1]==f'n127.0.0.1:{port}',listener
   record=dict(label=label,pid=proc.pid,listener=listener,status=status,body=body.decode(),cargo_stdout=ref.decode(),changed=bool(i),empty_at_launch=empty,address_ms=addr,response_since_launch_ms=full)
   with (e/'http.jsonl').open('a') as f: print(json.dumps(record),file=f)
 finally:
  os.killpg(proc.pid,signal.SIGTERM) if proc.poll() is None else None
  proc.wait(timeout=10); log.close()
ports()
for ver in ['0.1.39','0.1.40']:
 with (e/('upgrade-'+ver+'.log')).open('wb') as f:
  s.run(['cargo','install','--locked','--offline','--root',h,'rusterpret@'+ver],env=env,stdout=f,stderr=s.STDOUT,check=True)
  f.write(run([h/'bin/rusterpret','--version']))
 serve(ver,ver=='0.1.39',False)
cache=p/'cold-cache';env['RUSTERPRET_CACHE']=str(cache)
serve('cold-0.1.40',True,True)
ports(); (e/'ports.txt').write_text('127.0.0.1:26900–26919 vor und nach den HTTP-Läufen erfolgreich gebunden.\n')
