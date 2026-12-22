from pathlib import Path
import subprocess as sp,os,re
r=Path(os.environ['R'])
out=r/'out'
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding',CARGO_TARGET_DIR=str(r/'hbuild'))
def binary(tree,kind):
    return next(p for p in (r/tree).glob('debug/build/rusterpret/*/out/'+kind+'-*') if p.is_file() and os.access(p,os.X_OK) and '.' not in p.name)
def run(b,n,args,log,sk):
    with log.open('wb') as f:
        return sp.run([b,'--exact',n,*args],env=dict(env,RUSTERPRET_TEST_SKIPS=str(sk)),cwd=r/('candidate' if str(b).startswith(str(r/'build')+'/') else 'harness'),stdout=f,stderr=sp.STDOUT).returncode
h=binary('hbuild','acceptance')
pre=r/'logs/preflight-final'
assert run(h,'private_fixed_port_preflight',['--show-output'],pre,r/'logs/preflight-skip')==0
for pid,port in zip(re.search(r'root=(\d+) child=(\d+)',pre.read_text()).groups(),[21918,21919]):
    assert f'{pid} requested={port} actual={port} result=0' in (r/'logs/binds.log').read_text().splitlines()
    assert f'{pid} {port} 127.0.0.1:{port}' in (r/'data/listener.log').read_text().splitlines()
single='the_prepared_library_holds_no_path_of_the_toolchain'
with (out/'child-toolchain').open('w') as f:
    for command in [['rustc','-vV'],['cargo','-Vv']]:
        sp.run(command,env=env,cwd=r/'cand/tmp',check=True,stdout=f)
singles=[n for n in sp.check_output([h,'--list'],text=True).splitlines() if n.startswith(('an_error_in_a_local_library_and_in_a_crate_of_a_registry','a_function_the_loader_runs_before_or_after_main','a_link_that_leads_nowhere_is_the_diagnostic','without_the_interface_a_crate_that_takes_in_a_named_pipe'))]
assert len(singles)==4
for line in singles:
    name=line.split(':')[0]
    sk=out/('single-'+name+'.tsv')
    rc=run(h,name,['--nocapture'],r/'raw'/('single-'+name+'.txt'),sk)
    with (out/'singles.rc').open('a') as f: print(name,rc,file=f)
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
