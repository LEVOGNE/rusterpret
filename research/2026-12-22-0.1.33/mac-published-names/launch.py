from pathlib import Path
import subprocess as s,os,re,sys
r=Path.cwd(); o=r/'out'
env=dict(os.environ,RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUST_TEST_THREADS='1',RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race,duration')
p=s.run(['cargo','run','--locked','--quiet','--','darwin'],cwd=r/'reference',env=env,capture_output=True)
(o/'native.txt').write_text(f'Soll: reference darwin / 17\nIst: {p.stdout.decode()}Exit: {p.returncode}\n'); assert (p.returncode,p.stdout)==(17,b'reference darwin\n')
b=next(p for p in (r/'harness/target/debug/build/rusterpret').glob('*/out/acceptance-*') if os.access(p,os.X_OK))
f=s.check_output([b,'private_fixed_port_preflight','--exact','--show-output'],cwd=r/'harness',env=dict(env,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib')),text=True); (o/'preflight.txt').write_text(f)
for pid,port in zip(re.search(r'root=(\d+) child=(\d+)',f).groups(),[23338,23339]):
 assert f'{pid} {port} 127.0.0.1:{port}' in (o/'binds.log').read_text().splitlines() and f'{pid} requested={port} actual={port} result=0' in (o/'sysbind.log').read_text().splitlines()
env['CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER']=f'{sys.executable} {r}/suite_runner.py'
with (o/'suite.log').open('wb') as f:p=s.run(['cargo','test','--locked','--','--show-output'],env=env,cwd=r/'tag',stdout=f,stderr=s.STDOUT)
(o/'suite-exit').write_text(str(p.returncode))
