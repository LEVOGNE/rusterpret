from pathlib import Path
import os,subprocess,re
r=Path(__file__).resolve().parent
e=r/'evidence'
d=e/'nachpruefung';d.mkdir(exist_ok=True)
env=dict(os.environ,CARGO_HOME=str(r/'cargohome'))
env.pop('CARGO_NET_OFFLINE',None)
for line in (e/'inventar.tsv').read_text().splitlines():
 n,status=line.split('\t')
 if status!='fehlgeschlagen':continue
 raw=(e/'raw'/(n+'.log')).read_text(errors='replace')
 if 'offline mode' not in raw and 'the control: cargo without --frozen' not in raw:continue
 with (d/(n+'.log')).open('wb') as f:
  p=subprocess.run(['cargo','test','--locked','--test','acceptance',n,'--','--exact','--show-output'],cwd=r/'source',env=dict(env,RUSTERPRET_TEST_SKIPS=str(d/(n+'.tsv'))),stdout=f,stderr=subprocess.STDOUT)
 print(n,p.returncode)
