from pathlib import Path
import collections as co,re,subprocess as sp, json
d=Path(__file__).resolve().parent;r=d.parent
known=lambda p:set(re.findall(r'^(.+): test$',(d/p).read_text(),re.M))
allnames=known('orig-acceptance.list');ign=known('orig-acceptanceIgnored.list')
s=(r/'tag/tests/acceptance.rs').read_text()
rows={}
for line in (d/'executed.tsv').read_text().splitlines():
 n,status,rc=line.split('\t');assert n not in rows
 raw=d/'tests'/(n+'.txt');skip=raw.with_suffix('.skips')
 assert raw.exists()
 why=' | '.join(skip.read_text().splitlines()) if skip.exists() else ''
 rows[n]=[status,'ja',rc,why or ('siehe Testprotokoll' if status=='fehlgeschlagen' else '')]
for n in ign:
 pos=s.index('fn '+n+'('); attr=s[s.rfind('#[test]',0,pos):pos];m=re.search(r'ignore\s*=\s*"([^"]+)',attr)
 assert n not in rows;rows[n]=['ignoriert','nein','',m[1] if m else 'libtest --ignored']
for line in (d/'exclusions.tsv').read_text().splitlines():
 n,why=line.split('\t');assert n not in rows;rows[n]=['ausgeschlossen','nein','',why]
assert set(rows)==allnames
(d/'Inventar.tsv').write_text('Originaltest\tStatus\tGestartet\tExitcode\tGrund\n'+''.join('\t'.join([n]+rows[n])+'\n' for n in sorted(rows)))
tot=co.Counter(dict.fromkeys(['bestanden','Teilauslassung','ausgelassen','ignoriert','ausgeschlossen','fehlgeschlagen'],0));tot.update(row[0] for row in rows.values());a=co.Counter();b=co.Counter()
for l in (d/'listener.log').read_text().splitlines():
 pid,p,got=re.fullmatch(r'(\d+) (\d+) 127\.0\.0\.1:(\d+)',l).groups()
 assert (p=='0' or p==got) and 28060<=int(got)<=28079;a[pid,got]+=1
for l in (d/'binds.log').read_text().splitlines():
 pid,p,got,rc=re.fullmatch(r'(\d+) requested=(\d+) actual=(\d+) result=(\d+)',l).groups()
 if rc=='0':
  assert 28060<=int(got)<=28079;b[pid,got]+=1
 else:assert got=='0'
assert a==b,(a-b,b-a)
tag=sp.check_output(['git','-C',r/'tag','rev-parse','refs/tags/v0.1.28^{commit}'],text=True).strip()
assert json.loads((d/'vcs.json').read_text())['git']['sha1']==tag
assert not sp.check_output(['git','-C',r/'tag','status','--porcelain'])
assert len((d/'product.jsonl').read_text().splitlines())==6
print(tag,dict(tot),'Portbindungen',sum(b.values()),'Ports',sorted({int(k[1]) for k in b}))
(d/'Bericht.md').write_text(f"""# Rusterpret v0.1.28 auf macOS 27.3 arm64

Der offizielle annotierte Tag und die Git-Metadaten des frisch mit Cargo installierten Pakets rusterpret 0.1.28 zeigen auf `{tag}`. Geprüft mit nightly-2026-11-14, natürlichem Hostziel und privaten Verzeichnissen. Der Originalcheckout ist sauber.

## Ergebnisse

{len(rows)} Originaltests im Integrationstarget, keine Binär-Unittests. Ergebnis je Test in Inventar.tsv. Summen: {dict(tot)}. Für diesen Lauf gab es Ausnahmen. Der gemischte Modultest mit FIFO und Geräteverweisen wurde einschließlich seines Socketzweigs ausgelassen. Die Begründungen stehen im Inventar, die vom Testprozess geschriebenen Skip-Dateien bei den Rohprotokollen.

Der Dokumenten- und Installertest lief direkt am Originaltag. Das Paket besitzt kein Bibliotheksziel für Cargo-Rustdoc-Tests. Der Regressionstest für Neuübersetzung lief einmal und zählt einmal. Zusätzlich lieferte das installierte Original nach Änderungen an Seite und lokaler Bibliothek in beiden Betriebsarten jeweils HTTP 200 mit den Werten 41, 42 und 43. Jede Antwort stimmt mit einem frischen Cargo-Aufruf überein. Je Betriebsart blieb die Server-PID über alle drei Antworten gleich.

## Prüfbedingungen

Original und private Prüfkopie wurden mit cargo test --locked --no-run gebaut. Ihre Inventare stimmen bis auf den zusätzlichen Festport-Preflight überein. Die ausgewählten Tests liefen seriell einzeln mit --exact und --show-output. Der Testprozess erhielt keine Zielvorgabe und kein RUSTERPRET_TEST_SKIP. Referenzarchiv 01a2985e-0185-73fe-a632-5ab59ce63c02 diente dem Portverfahren. Die Quellensichtung und die Auswahldatei gehören zum aktuellen Tag.

Nach dem Festport-Preflight an 28078 und 28079 wurden die Bindungen durch die private Listener-Instrumentierung und die Systembindung protokolliert. Beide Logs stimmen für alle {sum(b.values())} erfolgreichen Bindungen einschließlich Preflight überein. Die IP-Adresse war jeweils 127.0.0.1, die verwendeten Ports waren {sorted({int(k[1]) for k in b})}. Das installierte Original lief separat mit expliziten Ports 28076 und 28077. Endkontrolle.txt enthält den Abschlussbefund.
""")
