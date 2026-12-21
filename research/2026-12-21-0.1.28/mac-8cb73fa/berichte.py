from pathlib import Path
import collections,re
d=Path(__file__).parent
rows={s.split('\t')[0]:s.split('\t')[1] for s in (d/'L1-Inventar.tsv').read_text().splitlines()}; counts=collections.Counter(rows.values())
for source,out in [('targeted','Einzelpruefungen.tsv'),('historisch.tsv','Fruehere-FIFO-Auslassungen.tsv')]:
 with (d/out).open('w') as f:
  for line in (d/source).read_text().splitlines():
   n=line.split('\t')[0];print(n,rows[n],sep='\t',file=f)
with (d/'Teilpruefungen.tsv').open('w') as f:
 for s in sorted((d/'L1').glob('*.skips')):
  for line in s.read_text().splitlines():print(line,file=f)
