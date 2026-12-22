from pathlib import Path
import os,subprocess as sp,sys,re,socket
r=Path.cwd(); o=r/'out'
for n in ('skips','raw','einzeln'): (o/n).mkdir()
env=dict(os.environ,RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUST_TEST_THREADS='1',CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=f'{sys.executable} {r}/runner.py',RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race')
def run(name,args,cwd='harness',codes=(0,),env=env):
 p=sp.run(args,cwd=r/cwd,stdout=sp.PIPE,stderr=sp.STDOUT,env=env)
 (o/name).write_bytes(p.stdout); assert p.returncode in codes,(name,p.returncode)
 return p.stdout.decode(errors='replace')
for cmd,ver in [('rustc','-vV'),('cargo','-Vv')]:run(cmd,[cmd,ver],'reference')
assert run('native',['cargo','run','--locked','--quiet','--','darwin'],'reference',(17,))=='reference darwin\n'
(o/'native-exit').write_text('17\n')
def case(n,args):
 return run('einzeln/'+n+'.txt',['cargo','test','--locked','--test','acceptance','--',n,'--exact',*args],env=dict(env,RUSTERPRET_TEST_SKIPS=str(o/'einzeln'/(n+'.tsv'))))
fixed=case('private_fixed_port_preflight',['--nocapture'])
x=re.search(r'root=(\d+) child=(\d+)',fixed); assert x
for pid,port in zip(x.groups(),[25178,25179]):
 assert f'{pid} {port} 127.0.0.1:{port}' in (o/'binds.log').read_text()
 assert f'{pid} requested={port} actual={port} result=0' in (o/'sysbind.log').read_text()
for n,args in [('a_preparation_of_the_standard_library_that_dies_is_an_answer_and_the_next_request_tries_again',[]),('a_standard_library_that_another_process_prepares_is_waited_for_with_a_line_and_a_limit',[]),('cold_start_of_two_servers_on_one_cache_prepares_once_and_a_lock_given_back_is_followed',['--ignored'])]:
 assert '1 passed; 0 failed' in case(n,['--nocapture',*args])
p=sp.run(['cargo','test','--locked','--','--show-output'],cwd=r/'harness',env=env,stdout=(o/'suite.log').open('wb'),stderr=sp.STDOUT)
(o/'suite-exit').write_text(str(p.returncode)+'\n')
