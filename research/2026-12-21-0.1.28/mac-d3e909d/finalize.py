from pathlib import Path
import collections,re,json,subprocess
d=Path(__file__).resolve().parent
w=d.parent
known=set(re.findall(r'^(.+): test$',(d/'original-acceptance.list').read_text(),re.M));assert len(known)==411
selected=(d/'selection').read_text().splitlines()+(d/'extra').read_text().splitlines()
ignored=set(re.findall(r'^(.+): test$',(d/'ignored').read_text(),re.M))
exc=dict(l.split('\t',1) for l in (d/'exclusions.tsv').read_text().splitlines())
for n in (d/'extra').read_text().splitlines():del exc[n]
rows={};totals=collections.Counter()
for l in (d/'neu/status.tsv').read_text().splitlines():
 n,status,rc,mode=l.split('\t');assert n in selected and n not in rows
 assert (d/'neu'/(n+'.txt')).is_file()
 rows[n]=(status,'Neulauf',mode);totals[status]+=1
assert set(rows)==set(selected) and len(rows)==len(selected)
for n,why in exc.items():
 assert n not in rows
 rows[n]=('ignoriert' if n in ignored else 'ungeprüft','kein Lauf',why)
assert rows.keys()==known
(d/'Inventar.tsv').write_text('Test\tStatus\tHerkunft\tAufruf oder Grund\n'+''.join(n+'\t'+'\t'.join(rows[n])+'\n' for n in sorted(rows)))
listener=collections.Counter();binds=collections.Counter()
for l in (d/'listener.log').read_text().splitlines():
 pid,p,ip=re.fullmatch(r'(\d+) (\d+) 127\.0\.0\.1:(\d+)',l).groups()
 assert (p=='0' or p==ip) and 23940<=int(ip)<=23959
 listener[pid,ip]+=1
for l in (d/'binds.log').read_text().splitlines():
 pid,asked,got,result=re.fullmatch(r'(\d+) requested=(\d+) actual=(\d+) result=(\d+)',l).groups()
 if result=='0':
  assert 23940<=int(got)<=23959
  binds[pid,got]+=1
 else: assert got=='0'
assert listener==binds
assert not subprocess.check_output(['git','-C',str(w/'src'),'status','--porcelain'])
sock=list(map(json.loads,(d/'socket-results').read_text().splitlines()))
print(totals,'ignore',len(ignored),'other',len(exc)-len(ignored),'ports',sum(binds.values()),sorted({k[1] for k in binds}))
for s in sock:print(s['api'],[(x['status'],x['seconds']) for x in s['results']])
