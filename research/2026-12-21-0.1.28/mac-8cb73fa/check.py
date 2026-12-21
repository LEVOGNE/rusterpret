from pathlib import Path
import re,collections,subprocess
d=Path(__file__).parent;w=d.parent
known=set(re.findall(r'^(.+): test$',(d/'original.list').read_text(),re.M)); excl=dict(l.split('\t',1) for l in (d/'exclusions.tsv').read_text().splitlines());sel=set((d/'selection').read_text().splitlines())
assert len(known)==410 and sel|excl.keys()==known and not sel&excl.keys()
for label in ['L1','L2']:
 root=d/label
 if not root.exists(): continue
 status={}; rows=(root/'status.tsv').read_text().splitlines()
 for row in rows:
  n,st,code,mode=row.split('\t');assert n in sel and n not in status and (root/(n+'.txt')).is_file();status[n]=st
 if set(status)!=sel: raise ValueError(f'{label}: {len(sel-status.keys())} offen')
 result=status|excl;(d/(label+'-Inventar.tsv')).write_text(''.join(f'{n}\t{result[n]}\n' for n in sorted(known)))
 print(label,collections.Counter(result.values()))
ports=[]
for l in (d/'binds.log').read_text().splitlines():
 pid,asked,got,result=map(int,re.fullmatch(r'(\d+) requested=(\d+) actual=(\d+) result=(\d+)',l).groups())
 if result==0:assert 26040<=got<=26059;ports.append(got)
 else:assert got==0
print('bind',len(ports),sorted(set(ports)))
listeners=(d/'listener.log').read_text().splitlines()
for line in listeners:assert re.fullmatch(r'\d+ \d+ 127\.0\.0\.1:(2604\d|2605\d)',line)
print('Listener',len(listeners))
p=subprocess.run(['git','status','--porcelain'],cwd=w/'src',capture_output=True,check=True);assert not p.stdout
print('Originalcheckout sauber')
