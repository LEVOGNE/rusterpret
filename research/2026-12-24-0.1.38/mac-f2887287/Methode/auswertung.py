import os,re,json,ast
from pathlib import Path
from collections import defaultdict
root=Path(os.environ['TMPDIR']);e=root/'evidence';o=root/'out'
def case(p):return re.search(r'/rusterpret-\d+-(.+?)/',p)[1]
def clean(s):return s.replace(str(root),'<Prüfordner>').replace(str(Path.home()),'<Home>')
native=defaultdict(list)
for l in (e/'mixed-native').read_text().splitlines():
 p,rc,raw=l.split(' ',2);native[case(p)].append((rc,ast.literal_eval(raw).splitlines()))
rows=[]
for f in sorted(e.glob('http-*'),key=lambda f:f.stat().st_mtime_ns):
 b=f.read_bytes();ix=0
 while b:
  p,b=b.split(b'\n',1); n=case(p.decode()); pid=int(p.split()[-1]); h,b=b.split(b'\r\n\r\n',1);length=int(re.search(rb'Content-Length: (\d+)',h,re.I)[1]); code=int(h.split()[1]);body=clean(b[:length].decode());b=b[length:]
  if n.startswith('mixed-') and n != 'mixed-switch':
   exp=native[n][0][1][ix] if native[n] else None
   got=f'{ix} '+('panic' if code==500 else body.strip())
   rows.append([n,pid,ix,code,body,exp,None if exp is None else got==exp])
  elif n.startswith('instanced-pointer-'):
   rows.append([n,pid,ix,code,body,native[n],None])
  ix+=1
(o/'Vergleich.jsonl').write_text(''.join(json.dumps(dict(zip(('Fall','PID','Aufruf','HTTP','Antwort','Cargo','Gleich'),r)),ensure_ascii=False)+'\n' for r in rows))
for n in sorted(set(r[0] for r in rows)):
 group=[r for r in rows if r[0]==n];print(n,len(group),[r[3] for r in group],set(r[6] for r in group))
