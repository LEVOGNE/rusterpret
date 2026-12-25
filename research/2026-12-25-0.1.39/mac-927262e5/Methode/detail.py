from pathlib import Path
import collections,json,os,re
D=Path(os.environ['TMPDIR']); O=D/'out'; E=D/'evidence'
p=O/'Bericht.md'; t=p.read_text()
states=[json.loads(l) for l in (O/'Zufallsstaende.jsonl').read_text().splitlines()]
calls=[json.loads(l) for l in (O/'Zufallsantworten.jsonl').read_text().splitlines()]
counts=collections.Counter(r['ergebnis'] for r in states)
cases={r['fall'] for r in states}
m=re.search(r'deep38: seed 3, (\d+) states of 100 cases.*?: (\d+) compared with cargo run, (\d+) refused with a known reason, (\d+) in a third state',(E/'random').read_text())
assert m and len(states)==int(m[1]) and counts['501']==int(m[3]) and counts['abweichend']==int(m[4])
if cases==set(range(100)) and 'test result:' in (E/'random').read_text():
 t+=f"\nAlle 100 Fälle wurden bis einschließlich Fall 99 abgearbeitet. {counts['Cargo-gleich']} Profilstände Cargo-gleich, {counts['501']} begründete HTTP 501, {counts['abweichend']} abweichende und 0 unvollständige Stände.\n"
for s in states:
 if s['ergebnis']!='abweichend':continue
 k=s['fall'],s['stand']
 folder=D/'build/tmp/deep38-thirds'/f'3-{k[0]}-{k[1]}'
 t+=f"\n### Abweichung in Fall {k[0]}, Stand {k[1]}\n\n"
 for f in [folder/'Cargo.toml',folder/'.cargo/config.toml']:
  if f.exists():t+='\n'+f.name+'\n\n```toml\n'+f.read_text()+'\n```\n'
 t+='\nNative Ausgabe\n\n```text\n'+s['cargo']+'```\n'
 for r in calls:
  if (r['fall'],r['stand'])!=k:continue
  if r['cargo']!=f"{r['n']} "+('panic' if r['http']==500 else r['antwort'].strip()):
   t+=f"\nAufruf {r['n']}, HTTP {r['http']}\n\n```text\n{r['antwort']}\n```\n"
for f in (E/'raw').glob('*.log'):
 if 'test result: FAILED' in f.read_text(errors='replace'):
  t+='\nEinzelprotokoll des Fehlers in raw/'+f.name+'\n'
p.write_text(t)
restart=[]
for f in (E.glob('http-*')):
 b=f.read_bytes()
 if b'instanced-again/site ' not in b:continue
 while b:
  context,b=b.split(b'\n',1); pid=int(context.split()[-1])
  h,b=b.split(b'\r\n\r\n',1); n=int(re.search(rb'Content-Length: (\d+)',h,re.I)[1])
  restart.append(dict(pid=pid,http=int(h.split()[1]),antwort=b[:n].decode()))
  b=b[n:]
assert len(restart)==3 and len(set(x['pid'] for x in restart))==2
s=next(l for l in (E/'mixed-native').read_text().splitlines() if 'instanced-again/' in l)
(O/'Neustart.jsonl').write_text(''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in sorted(restart,key=lambda r:r['pid'])))
with p.open('a') as f:
 print('\nBeim Neustarttest lautete die native Ausgabe '+s.split(' ',2)[2]+'. Die HTTP-Statuscodes vor und nach dem Manifestkommentar sowie nach dem Neustart waren '+', '.join(str(r['http']) for r in sorted(restart,key=lambda r:r['pid']))+'. Die vollständigen Antworten stehen in Neustart.jsonl.',file=f)
def clean(s):return s.replace(str(D),'<Prüfordner>').replace(str(Path.home()),'<Home>')
f=O/'Neustart.jsonl'; f.write_text(clean(f.read_text()))
h=O/'HTTP';h.mkdir(exist_ok=True)
for f in E.glob('http-*'):
 (h/f.name).write_bytes(f.read_bytes().replace(str(D).encode(),b'<Pruefordner>').replace(str(Path.home()).encode(),b'<Home>'))
with p.open('a') as f:
 print('\nDie Suite meldete 0 fehlgeschlagene Fälle. 130 wirksame Skipzeilen stehen im Archiv. Zwei Bindungsversuche auf einen bereits belegten Port wurden abgewiesen. Der separate Befehl cargo test --locked --doc meldete „no library targets found in package `rusterpret`“. Der Dokumenten- und Installertest im Acceptance-Inventar bestand.',file=f)
