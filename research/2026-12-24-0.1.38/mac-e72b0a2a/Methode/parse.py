import os,re,ast,json,collections
from pathlib import Path
d=Path(os.environ['TMPDIR']); e=d/'evidence'; out=d/'run/evidence'
def clean(s):
 return s.replace(str(d),'<Prüfordner>').replace(str(Path.home()),'<Home>')
def label(s):
 return re.search(r'/rusterpret-\d+-(.+?)/',s).group(1)
native=collections.defaultdict(list)
for l in (e/'mixed-native').read_text().splitlines():
 p,code,raw=l.split(' ',2); assert code=='0'; native[label(p)].append(ast.literal_eval(raw).splitlines())
rows=[]; states=[]
for f in sorted(e.glob('http-*')):
 b=f.read_bytes(); replies=[]
 while b:
  p,b=b.split(b'\n',1); name=label(p.decode()); pid=int(p.split()[-1]); h,b=b.split(b'\r\n\r\n',1)
  size=int(re.search(rb'Content-Length: (\d+)',h,re.I)[1]); status=int(h.split()[1]); body=clean(b[:size].decode()); b=b[size:]
  replies.append((status,body))
 def row(step,call,reply,expected=None):
  s,body=reply
  rows.append(dict(fall=name,pid=pid,schritt=step,aufruf=call,cargo=expected,status=s,antwort=body))
 if name.startswith('deep38-'):
  case=int(name.split('-')[-1]); matches=iter(native[name+'-native']); i=0; step=0
  while i<len(replies):
   probe=replies[i]; i+=1; row(step,'Probe /?n=0',probe)
   if probe[0]==501: verdict='501'; reason=probe[1]
   else:
    expected=next(matches); got=[]
    for n,line in enumerate(expected):
     status,body=replies[i]; i+=1; value='panic' if status==500 else body.strip() if status==200 else f'Status {status}'; got.append(f'{n} {value}'); row(step,f'/?n={n}',(status,body),line)
    verdict='Cargo-gleich' if got==expected else 'abweichend'; reason=''
   states.append((case,step,verdict,reason)); step+=1
  assert next(matches,None) is None
 elif name.startswith('mixed-'):
  expected=(native[name] or [[]])[0]
  for n,reply in enumerate(replies): row(0,f'/?n={n}',reply,expected[n] if expected else None)
 elif name=='instanced-stale':
  for n,reply in enumerate(replies): row(n,'/',reply,native[f'{name}-native-{n}'][0][0])
 else:
  for n,reply in enumerate(replies): row(n,'/',reply,native[name][0][0] if native[name] else None)
(out/'Antworten.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in rows))
(out/'Zufallsstaende.jsonl').write_text(''.join(json.dumps(dict(fall=c,stand=s,ergebnis=v,grund=g),ensure_ascii=False)+'\n' for c,s,v,g in sorted(states)))
print(len(set(s[0] for s in states)),collections.Counter(s[2] for s in states))
for r in rows:
 if not r['fall'].startswith('deep') and (r['aufruf'] in ('/','/?n=0')):print(r['fall'],r['pid'],r['cargo'],r['status'],r['antwort'][:100])
