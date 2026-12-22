from pathlib import Path
import os,subprocess as sp,sys
r=Path.cwd(); o=r/'out'
n='a_page_that_is_a_target_of_its_package_has_the_name_cargo_gives_that_target'
assert '1 passed; 0 failed' in (o/'einzeln'/f'{n}.txt').read_text()
env=dict(os.environ,CARGO_HOME=str(r/'ch'),RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUST_TEST_THREADS='1',CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=f'{sys.executable} {r}/runner.py',RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race')
p=sp.run(['cargo','test','--locked','--','--show-output'],cwd=r/'harness',env=env,stdout=(o/'suite.log').open('wb'),stderr=sp.STDOUT)
(o/'suite-exit').write_text(str(p.returncode)+'\n')
