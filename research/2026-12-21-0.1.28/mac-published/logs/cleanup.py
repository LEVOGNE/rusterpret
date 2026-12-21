from pathlib import Path
import os,subprocess as sp
d=Path(__file__).parent.resolve();w=d.parent
paths=[str(w/x)+'/' for x in ['tag','build','harness','hbuild','install','installbuild','tmp','cache','cargo','product-False','product-True']]
rows=[l.strip().split(None,2) for l in sp.check_output(['/bin/ps','-axo','pid=,ppid=,command='],text=True).splitlines() if l.strip()]
par={int(row[0]):int(row[1]) for row in rows};me=os.getpid();parents=set()
while me not in parents and me in par:parents.add(me);me=par[me]
left=[int(row[0]) for row in rows if len(row)>2 and int(row[0]) not in parents and any(s in row[2] for s in paths)]
def files(*args):
 r=sp.run(['/usr/sbin/lsof','-nP','-w',*args],capture_output=True,text=True);assert r.returncode in (0,1) and not r.stderr;return r.stdout.strip()
tcp=files('-iTCP:28060-28079','-sTCP:LISTEN');udp=files('-iUDP:28060-28079')
cwd=[l for l in files('-d','cwd','-Fn').splitlines() if l.startswith('n') and any(l[1:]==s[:-1] or l[1:].startswith(s) for s in paths)]
(d/'Endkontrolle.txt').write_text(f'Prozesse mit Prüfpfad im Aufruf: {left}\nArbeitsverzeichnisse in Checkout, Build, Cache oder Test-TMP: {cwd}\nTCP-Listener 28060–28079: {tcp or "keine"}\nUDP im Bereich: {udp or "keine"}\n')
assert not left and not cwd and not tcp and not udp
