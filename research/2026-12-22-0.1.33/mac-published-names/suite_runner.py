import os,re,sys,subprocess as sp
from pathlib import Path
r=Path(__file__).resolve().parent
o=r/'out'
b=Path(sys.argv[1]).resolve(); args=sys.argv[2:]
if b.parent.parent.parent.parent.parent != r/'tag/target/debug' and not b.is_relative_to(r/'tag/target/debug/build/rusterpret'):
 os.execv(b,[str(b),*args])
if args!=['--show-output']: os.execv(b,[str(b),*args])
k=b.name.split('-')[0]
def listing(extra,suf):
 t=sp.check_output([b,*extra,'--list'],text=True); (o/(k+suf)).write_text(t)
 return re.findall(r'^(.*): test$',t,re.M)
ns=listing([],'.list'); ig=listing(['--ignored'],'.ignored')
h=next(p for p in (r/'harness/target/debug/build/rusterpret').glob('*/out/'+k+'-*') if os.access(p,os.X_OK) and '.' not in p.name)
err=False
for n in sorted(ns,key=lambda n:n!='the_prepared_library_holds_no_path_of_the_toolchain'):
 status='ignoriert'
 if n not in ig:
  sk=o/'skips'/(n+'.tsv'); log=o/'raw'/(n+'.txt')
  exe=b if n=='documents_and_installer_stay_in_step' else h
  env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUSTERPRET_TEST_SKIPS=str(sk))
  with log.open('xb') as f: rc=sp.run([exe,'--exact',n,*args],cwd=r/('tag' if exe==b else 'harness'),env=env,stdout=f,stderr=sp.STDOUT).returncode
  s=sk.read_text() if sk.exists() else ''
  status='fehlgeschlagen' if rc or '1 passed; 0 failed' not in log.read_text(errors='replace') else 'ganz ausgelassen' if '\tthe test not run' in s else 'teilweise ausgelassen' if s else 'bestanden'
  err |= status=='fehlgeschlagen'
 with (o/'inventar.tsv').open('a') as f: print(k,n,status,sep='\t',file=f)
sys.exit(int(err))
