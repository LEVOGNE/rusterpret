import os,sys,subprocess,re
from pathlib import Path
r=Path(__file__).resolve().parent
o=r/'out'
binary=Path(sys.argv[1]).resolve()
args=sys.argv[2:]
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'))
known={p.resolve() for p in (r/'harness/target/debug/build/rusterpret').glob('*/out/*') if p.is_file() and re.fullmatch(r'(acceptance|rusterpret)-[0-9a-f]{16}',p.name)}
if binary not in known or args!=['--show-output']:
 os.execve(binary,[str(binary),*args],env)
def names(args):
 return re.findall(r'^(.*): test$',subprocess.check_output([binary,*args,'--list'],env=env,text=True),re.M)
ignored=set(names(['--ignored']))
failed=False
kind=binary.name.split('-')[0]
ns=names([])
if not ns:
 assert kind=="rusterpret"
 os.execve(binary,[str(binary),*args],env)
ns.sort(key=lambda n:n!='the_prepared_library_holds_no_path_of_the_toolchain')
for n in ns:
 if n=='private_fixed_port_preflight':continue
 status='ignoriert'
 if n=='a_page_that_is_a_target_of_its_package_has_the_name_cargo_gives_that_target':
  assert '1 passed; 0 failed' in (o/'einzeln'/f'{n}.txt').read_text()
  status='bestanden'
 elif n not in ignored:
  skip=o/'skips'/f'{n}.tsv'
  raw=o/'raw'/f'{n}.txt'
  with raw.open('wb') as f: proc=subprocess.run([binary,'--exact',n,*args],stdout=f,stderr=subprocess.STDOUT,env=dict(env,RUSTERPRET_TEST_SKIPS=str(skip)))
  s=skip.read_text() if skip.exists() else ''
  status='fehlgeschlagen' if proc.returncode or '1 passed; 0 failed' not in raw.read_text(errors='replace') else 'ganz ausgelassen' if '\tthe test not run' in s else 'teilweise ausgelassen' if s else 'bestanden'
  failed |= status=='fehlgeschlagen'
 with (o/'inventar.tsv').open('a') as f: print(kind,n,status,sep='\t',file=f)
sys.exit(int(failed))
