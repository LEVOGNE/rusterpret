import os,time,re
from pathlib import Path
p=Path('build/tmp')
seen=set()
with open('raw/seed-projects','w',buffering=1) as output:
 while not Path('raw/seed-exit').exists():
  for d in p.glob('*deep38-3-*'):
   m=re.fullmatch(r'rusterpret-\d+-deep38-3-(\d+)(?:-native)?',d.name)
   if m and m[1] not in seen:
    print(m[1],file=output); seen.add(m[1])
  time.sleep(0.25 if Path('raw/seed3').exists() else 1)
