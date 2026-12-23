from pathlib import Path
import subprocess as s, os,time,http.client,hashlib,secrets
d=Path.cwd(); site=d/'product';site.mkdir(); page=site/'index.rs'; e=d/'evidence'
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(d/'ports.dylib'),RUSTERPRET_TOKEN=secrets.token_hex(24),RUSTERPRET_CACHE=str(d/'prod-cache'))
binary=d/'install/bin/rusterpret'; port=25635
def fetch(p):
 for i in range(300):
  assert p.poll() is None
  c=http.client.HTTPConnection('127.0.0.1',port,timeout=120)
  try:
   c.request('GET','/'); r=c.getresponse();return r.status,r.read()
  except ConnectionRefusedError:time.sleep(.05)
  finally:c.close()
 raise TimeoutError
for phase in ('reload','alone','beside'):
 if phase=='beside':
  f=site/'<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs';f.parent.mkdir(parents=True);f.write_text('// eigene Projektdatei\n'*1100)
 page.write_text('pub fn run() -> i32 { '+('34' if phase=='reload' else 'Some(1).unwrap(2)')+' }\n')
 p=s.Popen([binary,'serve',site,'--api','--port',str(port)],env=env,stdout=s.DEVNULL,stderr=s.DEVNULL)
 try:
  status,body=fetch(p)
  if phase=='reload':
   print('GET /',p.pid,status,body);assert (status,body)==(200,b'34')
   page.write_text('pub fn run() -> i32 { 35 }\n');status,body=fetch(p);print('GET /',p.pid,status,body);assert (status,body)==(200,b'35')
  else:
   (e/(phase+'.body')).write_bytes(body)
   print(phase,p.pid,status,len(body),hashlib.sha256(body).hexdigest())
   assert status==500 and all(x in body for x in (b'method defined here',b'option.rs:1013:18',b'pub const fn unwrap(self) -> T'))
 finally:p.terminate();p.wait(timeout=15)
assert (e/'alone.body').read_bytes()==(e/'beside.body').read_bytes()
for m in ([],['--api']):
 arg=b'./site'+bytes([255]);assert not os.path.lexists(arg)
 p=s.Popen([binary,'serve',arg,'--port',str(port),*m],env=env,stdout=s.PIPE,stderr=s.PIPE)
 out,err=p.communicate(timeout=10)
 assert p.returncode==2 and b'is not valid UTF-8' in err and not out and not os.path.lexists(arg)
 assert not any(line.startswith(str(p.pid)+' ') for line in (e/'binds.log').read_text().splitlines())
 print('W11',m,p.pid,p.returncode,err.decode(errors='replace').strip(),'0 Bindungen')
