from pathlib import Path
import subprocess as s, os, json, http.client, secrets
r=Path.cwd()
env=dict(os.environ,CARGO_HOME=str(r/'ch'),RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(r/'matrix-cache'))
i=0
first,last,lib='second','first',False
site=r/'cases/0'
j=1
port=20897
with (r/'matrix-server.log').open('ab') as log:
 p=s.Popen([r/'fast/target/debug/rusterpret','serve',site,'--port',str(port)]+(['--api'] if j else []),env=dict(env,RUSTERPRET_TOKEN=secrets.token_urlsafe(32)),cwd=site,stdout=s.PIPE,stderr=log)
 try:
  for line in p.stdout:
   if line.startswith(b'http://'): break
  else:raise RuntimeError('Start fehlgeschlagen')
  assert p.poll() is None
  c=http.client.HTTPConnection('127.0.0.1',port,timeout=120)
  c.request('GET','/shared'); q=c.getresponse(); print(json.dumps(dict(order=[first,last],lib=lib,mode='api',status=q.status,output=q.read().decode()))); c.close()
 finally:p.terminate();p.wait(20)