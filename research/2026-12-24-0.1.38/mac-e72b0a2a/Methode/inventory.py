import os,re,collections,socket
from pathlib import Path
d=Path(os.environ['TMPDIR']); e=d/'evidence'; out=d/'run/evidence'
lines=(e/'inventar.tsv').read_text().splitlines(); listed=(e/'liste').read_text().splitlines(); seen={}; skips=[]
def clean(s):return s.replace(str(d),'<Prüfordner>').replace(str(Path.home()),'<Home>')
for l in lines:
 n,mode,status,_=l.split('\t'); assert n not in seen; f=e/'skips'/(n+'.tsv')
 if f.exists():skips.extend(f.read_text().splitlines())
 if n=='with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it' and status=='voll':status='teilweise'
 seen[n]=status
assert set(seen)==set(listed)
(out/'Inventar.tsv').write_text('Test\tErgebnis\n'+''.join(n+'\t'+s+'\n' for n,s in sorted(seen.items())))
(out/'Skipzeilen.tsv').write_text(clean('\n'.join(skips)+'\n'))
print(collections.Counter(seen.values())); print('Fehler:',[n for n,s in seen.items() if s=='fehlgeschlagen'])
binds=[tuple(map(int,re.fullmatch(r'(\d+) requested=(\d+) actual=(\d+) result=(\d+)',l).groups())) for l in (e/'binds.log').read_text().splitlines()]; assert all(21940<=a<=21959 for _,_,a,r in binds if not r)
print('Bindungen',len(binds),sum(not r for p,q,a,r in binds))
with (out/'Portabschluss.tsv').open('w') as f:
 for port in range(21940,21960):
  for family,addr in [(socket.AF_INET,'127.0.0.1'),(socket.AF_INET6,'::1')]:
   with socket.socket(family) as sock:
    sock.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1);sock.bind((addr,port));sock.listen();f.write(f'{addr}\t{port}\tfrei\n')
for name in ['binds.log','build','commit','delta','host','native','native-exit','preflight','random','suite','mixed-native']:
 (out/name).write_text(clean((e/name).read_text(errors='replace')))
(out/'raw').mkdir(exist_ok=True)
for f in (e/'raw').glob('*.log'):
 (out/'raw'/f.name).write_text(clean(f.read_text(errors='replace')))
