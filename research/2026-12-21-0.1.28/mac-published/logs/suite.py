from pathlib import Path
import subprocess as sp,re,os
r=Path(os.environ['R']); d=r/'logs'; out=d/'tests'; out.mkdir(exist_ok=True)
s=(r/'tag/tests/acceptance.rs').read_text()
rules=[('Geräte und FIFO-Modul', {82}),('FIFO als Sperre oder nicht reguläre Eingabe mit möglichem Hänger',{5,6,15,23,28,32,56,73,76,83,87,100,165,193,220}),('Gemischte Prüfung mit Zugriff oder Umleitung über Schutzgrenze',{54,126,157,25,30,31,39,40,43,48,49,50,59,71,91,93,96,97,115,116,140,141,150,156,158,161,162,167,168,169,170,171,172,173,203,216,242,243,304,307,314,338,341,343,347,352,354}),('Gezielte Ressourcenerschöpfung oder Zufallsanfragen',{211,238}),('Netzwerkoperation im Gast ohne abgesicherte Zielportwahl',{329})]
ids={i:k for k,nums in rules for i in nums}
reviews=[l.split() for l in (d/'review').read_text().splitlines()]
excluded={row[1]:ids[int(row[0])] for row in reviews if int(row[0]) in ids}
(d/'exclusions.tsv').write_text(''.join(f'{n}\t{k}\n' for n,k in excluded.items()))
b=(d/'binary').read_text(); orig=next(p for p in (r/'build/debug').rglob('acceptance-*') if p.is_file() and os.access(p,os.X_OK))
m=re.search(r'root=(\d+) child=(\d+)',(d/'preflight').read_text()); assert m and '1 passed' in (d/'preflight').read_text()
for pid,port in zip(m.groups(),[28078,28079]):
 assert f'{pid} requested={port} actual={port} result=0' in (d/'binds.log').read_text().splitlines()
 assert f'{pid} {port} 127.0.0.1:{port}' in (d/'listener.log').read_text().splitlines()
names=[row[1] for row in reviews if row[1] not in excluded]
names.sort(key=lambda n:(n not in [reviews[16][1],reviews[190][1]],n))
for n in names:
 raw=out/(n+'.txt'); skip=out/(n+'.skips')
 if raw.exists() and raw.stat().st_size:continue
 doc=n==reviews[190][1]
 with raw.open('w') as f:
  p=sp.run([orig if doc else b,'--exact',n,'--show-output'],cwd=r/('tag' if doc else 'harness'),env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUSTERPRET_TEST_SKIPS=str(skip),CARGO_TARGET_DIR=str(r/'hbuild')),stdout=f,stderr=sp.STDOUT)
 t=raw.read_text(errors='replace'); status='bestanden' if p.returncode==0 and '1 passed; 0 failed' in t else 'fehlgeschlagen'
 if status=='bestanden' and skip.exists():status='ausgelassen' if 'the test not run' in skip.read_text() else 'Teilauslassung'
 with (d/'executed.tsv').open('a') as f:print(n,status,p.returncode,sep='\t',file=f)
