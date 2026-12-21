from pathlib import Path
import subprocess as sp
r=Path.cwd()
actual=sp.check_output(['rustc','+nightly-2026-11-14','--print','sysroot'],text=True).strip()
paths={actual.encode(),str(Path(actual).resolve()).encode()}
with (r/'out/placed.tsv').open('w') as f:
 print('Cache\treguläre Dateien\tmit Platzhalter\tmit Toolchainpfad',file=f)
 for p in sorted((r/'hbuild/tmp/cache').glob('0.1.29-2-*-placed')):
  lib=p/'library'
  assert lib.is_dir() and not lib.is_symlink()
  files=list(lib.rglob('*'));assert not any(x.is_symlink() for x in files)
  content=[x.read_bytes() for x in files if x.is_file()]
  print(p.name,len(content),sum(b'<toolchain>/lib/rustlib/src/rust/library/' in x for x in content),sum(any(y in x for y in paths) for x in content),sep='\t',file=f)
