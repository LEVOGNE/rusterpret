from pathlib import Path
import os,sys,subprocess,re
r=Path(__file__).resolve().parent
s=r/'src'
sysroot=Path(subprocess.check_output(['rustc','+nightly-2026-11-14','--print','sysroot'],text=True).strip())
e=dict(os.environ,PATH=str(sysroot/'bin')+':'+os.environ['PATH'],HOME=str(r/'private-home'),TMPDIR=str(r/'worktmp'),CARGO_HOME=str(r/'cargo'),RUSTUP_TOOLCHAIN='nightly-2026-11-14',CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=str(r/'runner'),RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race')
assert 'CARGO_BUILD_TARGET' not in e
p=r/'proof'
def cmd(a,cwd):
 return subprocess.run(a,cwd=cwd,env=e,capture_output=True)
ref=r/'reference'
if sys.argv[1]=='pre':
 for a in [['rustc','-vV'],['cargo','-Vv'],['cargo','generate-lockfile','--offline'],['cargo','run','--locked','--offline','--quiet','--','42']]:
  v=cmd(a,ref)
  with (p/'referenz.txt').open('ab') as out:out.write((' '.join(a)+' exit '+str(v.returncode)+'\n').encode()+v.stdout+v.stderr)
  assert v.returncode==0
 assert v.stdout==b'Referenz 42\n'
exe=next(f for f in (s/'target/debug/build/rusterpret').glob('*/out/acceptance-*') if f.suffix=='' and os.access(f,os.X_OK))
if sys.argv[1]=='pre':
 v=cmd([r/'runner',exe,'private_port_proof','--ignored','--exact','--nocapture'],s)
 (p/'festport.txt').write_bytes(v.stdout+v.stderr)
 assert v.returncode==0
 parent,child=re.search(rb'parent=(\d+) child=(\d+)',v.stdout).groups()
 records=(p/'binds.tsv').read_text().splitlines()
 assert all(f'{pid.decode()} {port} 127.0.0.1:{port}' in records for pid,port in [(parent,21298),(child,21299)])
else:
 names=(r/'names').read_text().splitlines()
 assert len(set(names))==len(names)==20
 for n in names:
  e['RUSTERPRET_TEST_SKIPS']=str(p/'skips'/(n+'.tsv'))
  v=cmd([r/'runner',exe,n,'--exact','--show-output'],s)
  (p/'tests'/(n+'.txt')).write_bytes(v.stdout+v.stderr)
  print(n,v.returncode,flush=True)
