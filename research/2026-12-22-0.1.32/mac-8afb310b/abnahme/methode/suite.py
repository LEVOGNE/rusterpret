from pathlib import Path
import os,subprocess as sp,re
r=Path.cwd(); o=r/'out'; (o/'raw').mkdir(); (o/'skips').mkdir()
a='a_standard_library_that_another_process_prepares_is_waited_for_with_a_line_and_a_limit'
b='a_standard_library_prepared_after_a_failed_start_is_one_attempt_that_requests_share'
c='cold_start_of_two_servers_on_one_cache_prepares_once_and_a_lock_given_back_is_followed'
base='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race'
env=dict(os.environ,RUSTUP_TOOLCHAIN='nightly-2026-11-14',DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'))
def binary(tree,kind):
 return next(p for p in (r/tree).glob('target/debug/build/rusterpret/*/out/'+kind+'-*') if p.is_file() and os.access(p,os.X_OK) and '.' not in p.name)
def run(kind,n,args,orig=False,target=False):
 tree='src' if orig else 'harness'; skip=o/'skips'/(n+'.tsv')
 with (o/'raw'/(n+'.txt')).open('wb') as f: res=sp.run([binary(tree,kind),'--exact',n,*args],stdout=f,stderr=sp.STDOUT,cwd=r/tree,env=dict(env,RUSTERPRET_TEST_SKIP=base+('' if target else ',duration'),RUSTERPRET_TEST_SKIPS=str(skip)))
 data=(o/'raw'/(n+'.txt')).read_text(errors='replace'); s=skip.read_text() if skip.exists() else ''
 return 'fehlgeschlagen' if res.returncode or '1 passed; 0 failed' not in data else 'ganz ausgelassen' if '\tthe test not run' in s else 'teilweise ausgelassen' if s else 'bestanden'
for n in (a,b,c):
 status=run('acceptance',n,['--nocapture']+(['--ignored'] if n==c else []),target=True)
 with (o/'gezielt.tsv').open('a') as f: print(n,status,sep='\t',file=f)
import shutil; shutil.copytree(o/'raw',o/'gezielt-raw'); shutil.copytree(o/'skips',o/'gezielt-skips'); [p.unlink() for p in (o/'skips').glob('*.tsv')]
for kind in ('rusterpret','acceptance'):
 def ls(args): return re.findall(r'^(.*): test$',sp.check_output([binary('src',kind),*args,'--list'],text=True),re.M)
 names=ls([]); ignored=ls(['--ignored']); (o/(kind+'.list')).write_text('\n'.join(names)+'\n')
 names.sort(key=lambda n:n!='the_prepared_library_holds_no_path_of_the_toolchain')
 for n in names:
  status='ignoriert' if n in ignored else run(kind,n,['--show-output'],orig=n=='documents_and_installer_stay_in_step',target=n in (a,b))
  with (o/'inventar.tsv').open('a') as f: print(kind,n,status,sep='\t',file=f)
