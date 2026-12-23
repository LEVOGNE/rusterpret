import os,subprocess,secrets,http.client,time,json
from pathlib import Path
d=Path.cwd(); site=d/'extra-c14';site.mkdir();cache=d/'cache-c14';cache.mkdir(mode=0o700)
(site/'index.rs').write_text('pub fn run() -> i32 {\n    unsafe { std::arch::asm!(""); }\n    1\n}\n')
token=secrets.token_urlsafe(32)
p=subprocess.Popen([d/'src/target/debug/rusterpret','serve',site,'--api','--port','29057'],env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(d/'ports.dylib'),RUSTERPRET_TOKEN=token,RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(cache)),stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for i in range(600):
  assert p.poll() is None
  c=http.client.HTTPConnection('127.0.0.1',29057,timeout=60)
  try:
   c.request('GET','/');r=c.getresponse();b=r.read();break
  except ConnectionRefusedError:time.sleep(.05)
  finally:c.close()
 assert r.status==501;print('GET /',r.status,b.decode())
 c=http.client.HTTPConnection('127.0.0.1',29057,timeout=60)
 c.request('POST','/.rusterpret/api/run','{"page":"/"}',headers={'Authorization':'Bearer '+token,'Content-Type':'application/json'})
 r=c.getresponse();j=json.loads(r.read());c.close()
 print('API HTTP',r.status,'status',j['status'],'findings',j['error']['findings'])
 assert r.status==200 and j['status']==501 and len(j['error']['findings'])==1
finally:
 if p.poll() is None:p.terminate()
 p.wait(timeout=20)
