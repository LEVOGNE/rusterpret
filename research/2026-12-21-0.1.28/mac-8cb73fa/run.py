from pathlib import Path
import subprocess as sp,os,signal,re,sys,time,json
w=Path(os.environ['W']); d=w/'data'; label=sys.argv[1]; root=d/label; root.mkdir(exist_ok=True)
assert (d/'gate.ok').exists()
names=Path(sys.argv[2]).read_text().splitlines(); binary=(d/'binary').read_text()
for n in names:
 f=root/(n+'.txt'); assert not f.exists()
 skip=root/(n+'.skips')
 env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(w/'ports.dylib'),RUSTERPRET_TEST_SKIPS=str(skip),CARGO_TARGET_DIR=str(w/'testtarget'))
 mode='--nocapture' if n in (d/'targeted').read_text().splitlines() else '--show-output'
 with f.open('w') as log:
  p=sp.Popen([binary,'--exact',n,mode],cwd=w/'harness',env=env,stdout=log,stderr=sp.STDOUT,start_new_session=True)
  try:rc=p.wait(timeout=480)
  except sp.TimeoutExpired:
   os.killpg(p.pid,signal.SIGKILL);p.wait();rc=124
 out=f.read_text(errors='replace');status='bestanden' if rc==0 and '1 passed; 0 failed' in out else 'Fehler'
 if status=='bestanden' and skip.exists():status='voll ausgelassen' if 'the test not run' in skip.read_text() else 'teilweise ausgelassen'
 with (root/'status.tsv').open('a') as h: print(n,status,rc,mode,sep='\t',file=h)
