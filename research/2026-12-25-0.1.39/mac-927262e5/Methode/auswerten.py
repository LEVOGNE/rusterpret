from pathlib import Path
import ast,collections,json,os,re
D=Path(os.environ["TMPDIR"]); E=D/"evidence"; O=D/"out"
def clean(x):return x.replace(str(D),"<Prüfordner>").replace(str(Path.home()),"<Home>")
def dump(path,rows):
 (O/path).write_text(''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in rows))
natives=collections.defaultdict(list)
for s in (E/"mixed-native").read_text().splitlines():
 p,rc,raw=s.split(" ",2)
 key=re.search(r'/rusterpret-(\d+)-([^/]+)/',p).groups()
 natives[key].append((int(rc),ast.literal_eval(raw)))
groups=collections.defaultdict(list)
for f in E.glob("http-*"):
 b=f.read_bytes()
 while b:
  p,b=b.split(b'\n',1); test,name=re.search(r'/rusterpret-(\d+)-([^/]+)/',p.decode()).groups(); server=int(p.split()[-1])
  h,b=b.split(b'\r\n\r\n',1); size=int(re.search(rb'Content-Length: (\d+)',h,re.I)[1]); status=int(h.split()[1]);body=clean(b[:size].decode());b=b[size:]
  groups[test,name,server].append((status,body))
states=[]; calls=[]; instances=[]
for (test,name,server), replies in groups.items():
 if name.startswith('deep38-'):
  case=int(name.split('-')[-1]); expected=iter(natives[test,name+'-native']); i=0; step=0
  while i<len(replies):
   status,body=replies[i]; i+=1
   st=dict(fall=case,stand=step,pid=server,http=status,probe=body);step+=1
   if status==501: st['ergebnis']='501'
   else:
    rc,raw=next(expected);st['cargo']=raw;assert rc==0
    values=[]
    for n,line in enumerate(raw.splitlines()):
     status,body=replies[i];i+=1
     calls.append(dict(fall=case,stand=step-1,n=n,cargo=line,http=status,antwort=body))
     values.append(f"{n} "+('panic' if status==500 else body.strip() if status==200 else f'Status {status}'))
    st['ergebnis']='Cargo-gleich' if raw.splitlines()==values else 'abweichend'
   states.append(st)
  assert next(expected,None) is None
 elif re.fullmatch('instanced-(?:two-(?:la|lb)-off|pointer-[ab]-off|dyn-[ab]-off|vtable)',name):
  rc,raw=natives[test,name][0]; assert rc==0 and len(replies)==1
  status,body=replies[0];instances.append(dict(test_pid=int(test),server_pid=server,profil=name,cargo=raw,http=status,antwort=body,gleich=raw.strip()==(body.strip() if status==200 else 'panic' if status==500 else '501')))
dump("Zufallsstaende.jsonl",sorted(states,key=lambda x:(x['fall'],x['stand'])))
dump("Zufallsantworten.jsonl",sorted(calls,key=lambda x:(x['fall'],x['stand'],x['n'])))
dump("Instanzstarts.jsonl",sorted(instances,key=lambda x:(x['profil'],x['server_pid'])))
print(len(set(r['fall'] for r in states)),collections.Counter(r['ergebnis'] for r in states),len(instances))
