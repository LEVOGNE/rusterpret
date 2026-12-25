from pathlib import Path
import os,subprocess as s,urllib.request as u,urllib.error,time,json
d=Path.cwd()
site=d/'overflow'
env=dict(os.environ,CARGO_HOME=str(d/'two'),RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUSTERPRET_CACHE=str(d/'mix-cache'),RUSTERPRET_TETHER='1')
native=[s.run(['cargo','run','--quiet','--offline','--',str(n)],cwd=site,env=env,capture_output=True) for n in range(3)]
p=s.Popen([d/'two/bin/rusterpret','serve','.','--port','23254'],cwd=site,env=env,stdin=s.PIPE,stdout=s.PIPE,stderr=s.STDOUT)
try:
 for line in p.stdout:
  if b'http://127.0.0.1:23254/' in line:break
 else:raise RuntimeError('Adresse fehlt')
 for n,ref in enumerate(native):
  try:r=u.urlopen('http://127.0.0.1:23254/?n='+str(n),timeout=120)
  except urllib.error.HTTPError as ex:r=ex
  with r:print(json.dumps(dict(n=n,native_exit=ref.returncode,stdout=ref.stdout.decode(),stderr=ref.stderr.decode(),http=r.status,body=r.read().decode()),ensure_ascii=False),flush=True)
finally:
 p.stdin.close(); p.wait(timeout=20)
