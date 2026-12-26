from pathlib import Path
import subprocess as s, os,time,shutil,json
p=Path.cwd(); e=p/'evidence'; tool='nightly-2026-11-14'
def snap(name):
 with (e/name).open('w') as f:
  for a in [['rustup','-V'],['rustup','toolchain','list'],['rustup','component','list','--installed','--toolchain',tool],['rustc','+'+tool,'-vV'],['cargo','+'+tool,'-Vv']]:
   s.run(a,stdout=f,stderr=s.STDOUT,check=True)
