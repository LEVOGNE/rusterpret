from pathlib import Path
import re
d=Path(__file__).parent;s=(d.parent/'src/tests/acceptance.rs').read_text();orig=re.findall(r'^(.+): test$',(d/'original-acceptance.list').read_text(),re.M);ign=set(re.findall(r'^(.+): test$',(d/'ignored').read_text(),re.M))
with (d/'Quelleninventar.tsv').open('w') as f:
 print('Test','Quellzeile','Ignore-Begründung','Ground::runs (Art laut Prüfkörper)',sep='\t',file=f)
 for n in orig:
  idx=s.index('fn '+n+'('); at=s[:idx].rfind('#[test]');attr=s[at:idx];m=re.search(r'ignore\s*=\s*"([^"]+)',attr);b=s[idx:].split('\n}',1)[0];kinds=[]
  for group in re.findall(r'Ground::runs\(\s*"[^"]+",\s*&\[(.*?)\]',b,re.S):kinds+=re.findall(r'"([^"]+)"',group)
  print(n,1+s[:idx].count('\n'),m[1] if n in ign and m else '',','.join(kinds),sep='\t',file=f)
