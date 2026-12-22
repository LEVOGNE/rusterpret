from pathlib import Path
import os,subprocess as sp,sys,re,socket
r=Path.cwd(); o=r/'out'
env=dict(os.environ,RUSTUP_TOOLCHAIN='nightly-2026-11-14',RUST_TEST_THREADS='1',CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER=f'{sys.executable} {r}/runner.py',RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race')
p=sp.run(['cargo','test','--locked','--','--show-output'],cwd=r/'harness',env=env,stdout=(o/'suite.log').open('wb'),stderr=sp.STDOUT)
(o/'suite-exit').write_text(str(p.returncode)+'\n')
