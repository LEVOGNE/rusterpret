from pathlib import Path
import json,re
data=[json.loads(l) for l in Path('out/matrix.jsonl').read_text().splitlines()]
assert len(data)==66
lines=['Fall\tModus\tPID\tnatives Binary\tstdout exakt ohne Abschluss-LF\tPanic-Nutztext exakt\tOrt identisch']
for c in sorted({x['case'] for x in data}):
 rows=[x for x in data if x['case']==c]
 for mode in ['plain','api']:
  h=[x for x in rows if x['mode']==mode and x['phase']=='initial']
  assert [x['x'] for x in h]==[0,1] and h[0]['pid']==h[1]['pid']
  for b in sorted({x['binary'] for x in rows if x['mode']=='cargo'}):
   n=[x for x in rows if x.get('binary')==b];assert [x['rc'] for x in n]==[0,101]
   key=re.search(r'panicked at (.*?):\n([^\n]+)',n[1]['stderr'])
   got=re.search(r'panicked at (.*?):\n([^\n]+)',h[1]['body'])
   res=[n[0]['stdout'].removesuffix('\n')==h[0]['body'],bool(got and got[2]==key[2]),bool(got and got[1]==key[1])]
   lines.append('\t'.join(map(str,[c,mode,h[0]['pid'],b,*res])))
Path('out/vergleich.tsv').write_text('\n'.join(lines)+'\n')
def switched(mode):
 rows=[x for x in data if x['case']=='explicit' and x['mode']==mode and x['x']==0]
 assert len(set(x['pid'] for x in rows))==1 and [x['body'].split('::')[0] for x in rows]==['named_bin','rusterpret_source','named_bin']
 return rows[0]['pid']
Path('befund.txt').write_text(f'''## Produktbefunde

Bibliothek, Standardbinary, beide automatischen x-Ziele, explizites Binary und abweichender Bibliotheksname stimmen in beiden Modi mit Cargo überein. Das gilt auch für die Unterstriche im Crate-Namen des Pakets my-pack. Bei shared.rs meldet Cargo unter --bin second den Namen second und unter --bin first den Namen first. Rusterpret liefert bei beiden Servermodi first, obwohl second zuerst im Manifest steht. Die Vergleichstabelle hält je nativem Binary auch den Abgleich von Panic-Ort und Nutztext fest.

Beim Abruf über die pakettragende Workspace-Wurzel liefert member/src/main.rs in beiden Modi rusterpret_source. Natives cargo run -p my-pack --bin my-pack liefert my_pack. Der Panic-Ort stimmt überein, der Typ im Panic-Text weicht ab. Graph::named wertet nur die Ziele des Pakets am bedienten Wurzelmanifest aus. Beim separaten Start direkt im Mitglied unter einer virtuellen Workspace-Wurzel antworten beide Modi auf beide Aufrufe mit 501 und nennen den übergeordneten Workspace als Grund. Beim freiwilligen Modulfall liefert Cargo my_pack::foo und Rusterpret rusterpret_source.

Nach Umschreiben des expliziten Zielpfads im Manifest wechselte dieselbe URL von named_bin zu rusterpret_source und nach Wiederherstellung zurück zu named_bin, jeweils HTTP 200. Regulär blieb PID {switched('plain')} erhalten, mit --api PID {switched('api')}.

## Harnessbefunde

Beim ersten Start las das Matrixskript vor der Bereitschaftsmeldung die Meldung zur Cachevorbereitung. Es folgte die Korrektur des Wartens vor dem ersten HTTP-Messwert. Der erste API-Durchgang enthielt CARGO_NET_OFFLINE in der Serverumgebung und erhielt deshalb 501. Nur die betroffenen Requests wurden mit bereinigter Serverumgebung wiederholt. api-vorlauf.jsonl enthält die ausgesonderten Antworten. Der Cargo-Vortest und die Suite liefen getrennt von dieser zusätzlichen Matrix.
''')
