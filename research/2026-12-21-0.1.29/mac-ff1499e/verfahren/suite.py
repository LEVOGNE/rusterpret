from pathlib import Path
import subprocess as sp,os,re
r=Path(os.environ['R']);o=r/'out';raw=r/'raw';raw.mkdir(exist_ok=True);sk=o/'skips';sk.mkdir(exist_ok=True)
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration',CARGO_TARGET_DIR=str(r/'hbuild'))
def binary(tree,pattern):return next(p for p in (r/tree).glob('debug/build/rusterpret/*/out/'+pattern+'-*') if p.is_file() and os.access(p,os.X_OK) and '.' not in p.name)
def listing(b,*args):return sp.check_output([b,*args,'--list'],text=True)
excepted={'behind_the_interface_a_page_learns_nothing_from_a_guessed_path_of_the_toolchain','a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once'}
excepted.update({'while_the_interface_is_on_a_diagnostic_shows_the_source_of_a_dependency','while_the_interface_is_on_a_place_in_the_standard_library_is_named_with_a_placeholder'})
done={line.split('\t')[1] for line in (o/'suite.tsv').read_text().splitlines()} if (o/'suite.tsv').exists() else set()
pids=re.search(r'root=(\d+) child=(\d+)',(r/'logs/preflight').read_text()).groups()
for pid,port in zip(pids,[27098,27099]):
 assert f'{pid} requested={port} actual={port} result=0' in (r/'logs/binds.log').read_text().splitlines() and f'{pid} {port} 127.0.0.1:{port}' in (r/'data/listener.log').read_text().splitlines()
for pat in ['rusterpret','acceptance']:
 orig=binary('cand-target',pat); h=binary('hbuild',pat); ls=listing(orig); (o/(pat+'.list')).write_text(ls); ig=listing(orig,'--ignored');(o/(pat+'.ignored')).write_text(ig)
 for n in re.findall(r'^(.*): test$',ls,re.M):
  if n in done:continue
  if n in excepted: st='ungeprüft'
  elif n+': test\n' in ig:st='ignoriert'
  else:
   b=orig if n=='documents_and_installer_stay_in_step' else h
   f=raw/(n+'.txt');skip=sk/(n+'.tsv')
   with f.open('wb') as l:rc=sp.run([b,'--exact',n,'--show-output'],env=dict(env,RUSTERPRET_TEST_SKIPS=str(skip)),cwd=r/('cand' if b==orig else 'harness'),stdout=l,stderr=sp.STDOUT).returncode
   st='fehlgeschlagen' if rc or '1 passed; 0 failed' not in f.read_text(errors='replace') else 'ganz ausgelassen' if skip.exists() and '\tthe test not run' in skip.read_text() else 'teilweise ausgelassen' if skip.exists() else 'bestanden'
  with (o/'suite.tsv').open('a') as f:print(pat,n,st,sep='\t',file=f)
