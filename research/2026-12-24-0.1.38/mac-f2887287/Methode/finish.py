import os,re,socket,collections,shutil,json
from pathlib import Path
root=Path(os.environ['TMPDIR']); e=root/'evidence'; out=root/'out'
def clean(s):return s.replace(str(root),'<Prüfordner>').replace(str(Path.home()),'<Home>')
listed=(e/'liste').read_text().splitlines(); statuses={}; skips=[]
for l in (e/'inventar.tsv').read_text().splitlines():
 n,_,s,_=l.split('\t'); assert n not in statuses
 if s=='voll' and n=='with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it':s='teilweise'
 statuses[n]=s
 f=e/'skips'/(n+'.tsv')
 if f.exists():skips.extend(f.read_text().splitlines())
assert len(listed)==len(set(listed)) and set(listed)==set(statuses)
(out/'Inventar.tsv').write_text('Test\tErgebnis\n'+''.join(n+'\t'+s+'\n' for n,s in sorted(statuses.items())))
(out/'Skipzeilen.tsv').write_text(clean('\n'.join(skips)+'\n'))
binds=(e/'binds.log').read_text()
ports=[tuple(map(int,re.fullmatch(r'(\d+) requested=(\d+) actual=(\d+) result=(\d+)',l).groups())) for l in binds.splitlines()]
assert all(27420<=a<=27439 for _,_,a,r in ports if not r)
(out/'binds.log').write_text(binds)
with (out/'Portabschluss.tsv').open('w') as f:
 for port in range(27420,27440):
  for af,addr in [(socket.AF_INET,'127.0.0.1'),(socket.AF_INET6,'::1')]:
   with socket.socket(af) as sock:
    sock.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1);sock.bind((addr,port));sock.listen();f.write(f'{addr}\t{port}\tfrei\n')
(out/'raw').mkdir(exist_ok=True)
for f in (e/'raw').glob('*.log'):(out/'raw'/f.name).write_text(clean(f.read_text(errors='replace')))
for f in [*(e.glob('http-*')),e/'mixed-native']:
 if f.exists():
  dest=out/'vergleich';dest.mkdir(exist_ok=True);(dest/f.name).write_text(clean(f.read_text(errors='replace')))
for f in out.glob('*'):
 if f.is_file():f.write_text(clean(f.read_text(errors='replace')))
print(collections.Counter(statuses.values()),len(statuses),len(skips),len(ports),sum(r==0 for _,_,_,r in ports));print([n for n,s in statuses.items() if s=='fehlgeschlagen'])
