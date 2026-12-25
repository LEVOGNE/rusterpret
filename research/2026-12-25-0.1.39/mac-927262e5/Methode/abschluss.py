from pathlib import Path
import collections,json,os,re,socket,subprocess
d=Path(os.environ['TMPDIR']);e=d/'evidence';o=d/'out'
def clean(s):return s.replace(str(d),'<Prüfordner>').replace(str(Path.home()),'<Home>')
def names(p):return {s[:-6] for s in (e/p).read_text().splitlines() if s.endswith(': test')}
status={}; skipped=[]
for line in (e/'inventar.tsv').read_text().splitlines():
 n,_,v,_=line.split('\t');assert n not in status
 if n=='with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it' and v=='voll':v='teilweise'
 status[n]='vollständig' if v=='voll' else v
 if (f:=e/'skips'/(n+'.tsv')).exists():skipped+=f.read_text().splitlines()
assert set(status)==names('list-all')
assert {n for n,s in status.items() if s=='ignoriert'}==names('list-ignored')
(o/'Inventar.tsv').write_text('Test\tErgebnis\n'+''.join(n+'\t'+s+'\n' for n,s in sorted(status.items())))
(o/'Skipzeilen.tsv').write_text(clean('\n'.join(skipped)+'\n'))
for file in ['build','host','random','suite','preflight','native','native-exit','mixed-native','profile.jsonl','wiederholung','binds.log','commit','delta','eigen.jsonl','list-all','list-ignored']:
 (o/file).write_text(clean((e/file).read_text()))
(o/'raw').mkdir(exist_ok=True)
for f in (e/'raw').glob('*.log'):
 (o/'raw'/f.name).write_text(clean(f.read_text(errors='replace')))
(o/'Methode').mkdir(exist_ok=True)
for f in ['runner','env.sh','ports.c','probe.rs','eigen.py','auswerten.py','abschluss.py','prev/Gates.txt']:
 (o/'Methode'/Path(f).name).write_text(clean((d/f).read_text()))
binds=[tuple(map(int,re.fullmatch(r'(\d+) requested=(\d+) actual=(\d+) result=(\d+)',l).groups())) for l in (e/'binds.log').read_text().splitlines()]
assert all(27960<=a<=27979 for _,_,a,r in binds if not r)
with (o/'Portabschluss.tsv').open('w') as f:
 for port in range(27960,27980):
  for fam,addr in [(socket.AF_INET,'127.0.0.1'),(socket.AF_INET6,'::1')]:
   with socket.socket(fam) as sk:
    sk.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1);sk.bind((addr,port));sk.listen()
    print(addr,port,'frei',file=f,sep='\t')
print(collections.Counter(status.values()),'Skipzeilen',len(skipped),'Bindungen',len(binds),sum(not r for p,q,a,r in binds))
print([n for n,s in status.items() if s=='fehlgeschlagen'])
