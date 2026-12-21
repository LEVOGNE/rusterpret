from pathlib import Path
import os,json,re,subprocess as sp
r=Path(os.environ['R']); d=r/'logs'
for k in ['orig','h']:
 for v in map(json.loads,(d/(k+'.jsonl')).read_text().splitlines()):
  if v.get('executable') and v['profile']['test']:
   b=v['executable']; n=v['target']['name']
   for opt in [[],['--ignored']]:
    (d/(k+'-'+n+('Ignored' if opt else '')+'.list')).write_bytes(sp.check_output([b,'--list',*opt]))
   if k=='h' and n=='acceptance':(d/'binary').write_text(b)
a=lambda f:set(re.findall(r'^(.+): test$',(d/f).read_text(),re.M))
assert a('h-acceptance.list')==a('orig-acceptance.list')|{'private_fixed_port_preflight'}
assert a('orig-rusterpret.list')==a('h-rusterpret.list')==set()
s=(r/'tag/tests/acceptance.rs').read_text()
for i,n in enumerate(sorted(a('orig-acceptance.list')-a('orig-acceptanceIgnored.list'))):
 b=s.split('fn '+n+'(',1)[1].split('\n}',1)[0]
 print(i,n,' '.join(sorted(set(re.findall(r'mkfifo|/dev/\w+|Ground::\w+|Mistaken::\w+|Orphan::\w+|Booth::\w+|Sandbox::\w+|127\.0\.0\.1:\d+|UnixListener|symlink|isolation-probe',b)))))
