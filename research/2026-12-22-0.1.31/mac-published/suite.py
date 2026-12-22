from pathlib import Path
import subprocess as sp,os,re
r=Path(os.environ['R'])
out=r/'out'
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race',CARGO_TARGET_DIR=str(r/'hbuild'))
def binary(tree,kind):
    return next(p for p in (r/tree).glob('debug/build/rusterpret/*/out/'+kind+'-*') if p.is_file() and os.access(p,os.X_OK) and '.' not in p.name)
def run(b,n,args,log,sk):
    with log.open('wb') as f:
        return sp.run([b,'--exact',n,*args],env=dict(env,RUSTERPRET_TEST_SKIPS=str(sk)),cwd=r/('tag' if str(b).startswith(str(r/'build')+'/') else 'harness'),stdout=f,stderr=sp.STDOUT).returncode
h=binary('hbuild','acceptance')
pre=r/'logs/preflight-final'
assert run(h,'private_fixed_port_preflight',['--show-output'],pre,r/'logs/preflight-skip')==0
for pid,port in zip(re.search(r'root=(\d+) child=(\d+)',pre.read_text()).groups(),[25118,25119]):
    assert f'{pid} requested={port} actual={port} result=0' in (r/'logs/binds.log').read_text().splitlines()
    assert f'{pid} {port} 127.0.0.1:{port}' in (r/'data/listener.log').read_text().splitlines()
single='the_prepared_library_holds_no_path_of_the_toolchain'
with (out/'child-toolchain').open('w') as f:
    for command in [['rustc','-vV'],['cargo','-Vv']]:
        sp.run(command,env=env,cwd=r/'cand/tmp',check=True,stdout=f)
for pat in ['rusterpret','acceptance']:
    orig=binary('build',pat)
    def listing(args,file):
        v=sp.check_output([orig,*args,'--list'],text=True);(out/file).write_text(v);return re.findall(r'^(.*): test$',v,re.M)
    names=listing([],pat+'.list'); ignored=listing(['--ignored'],pat+'.ignored')
    if single in names: names=[single]+[n for n in names if n!=single]
    for n in names:
        if n in ignored:st='ignoriert'
        else:
            log=r/'raw'/(n+'.txt');sk=out/'skips'/(n+'.tsv')
            assert not log.exists()
            rc=run(orig if n=='documents_and_installer_stay_in_step' else binary('hbuild',pat),n,['--show-output'],log,sk)
            st='fehlgeschlagen' if rc or '1 passed; 0 failed' not in log.read_text(errors='replace') else 'ganz ausgelassen' if sk.exists() and '\tthe test not run' in sk.read_text() else 'teilweise ausgelassen' if sk.exists() else 'bestanden'
        with (out/'suite.tsv').open('a') as f:print(pat,n,st,sep='\t',file=f)
