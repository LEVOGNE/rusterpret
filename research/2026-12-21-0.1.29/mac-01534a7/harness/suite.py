from pathlib import Path
import subprocess as sp,os,re
r=Path(os.environ['R'])
out=r/'out'
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(r/'ports.dylib'),RUSTERPRET_TEST_SKIP='fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files',CARGO_TARGET_DIR=str(r/'hbuild'))
def binary(tree,kind):
    return next(p for p in (r/tree).glob('debug/build/rusterpret/*/out/'+kind+'-*') if p.is_file() and os.access(p,os.X_OK) and '.' not in p.name)
def run(b,n,args,log,sk):
    with log.open('wb') as f:
        return sp.run([b,'--exact',n,*args],env=dict(env,RUSTERPRET_TEST_SKIPS=str(sk)),cwd=r/('src' if b==binary('cand-target','acceptance') else 'harness'),stdout=f,stderr=sp.STDOUT).returncode
h=binary('hbuild','acceptance')
pre=r/'logs/preflight-final'
assert run(h,'private_fixed_port_preflight',['--show-output'],pre,r/'logs/preflight-skip')==0
for pid,port in zip(re.search(r'root=(\d+) child=(\d+)',pre.read_text()).groups(),[24538,24539]):
    assert f'{pid} requested={port} actual={port} result=0' in (r/'logs/binds.log').read_text().splitlines()
    assert f'{pid} {port} 127.0.0.1:{port}' in (r/'data/listener.log').read_text().splitlines()
special=['a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once','behind_the_interface_a_page_learns_nothing_from_a_guessed_path_of_the_toolchain','while_the_interface_is_on_a_diagnostic_shows_the_source_of_a_dependency','while_the_interface_is_on_a_place_in_the_standard_library_is_named_with_a_placeholder','a_folder_of_the_page_named_like_the_placeholder_of_the_toolchain_stays_its_own','the_playground_and_mcp_prepare_and_take_only_the_library_with_the_placeholder']
for pat in ['rusterpret','acceptance']:
    orig=binary('cand-target',pat)
    def listing(args,file):
        v=sp.check_output([orig,*args,'--list'],text=True);(out/file).write_text(v);return re.findall(r'^(.*): test$',v,re.M)
    names=listing([],pat+'.list'); ignored=listing(['--ignored'],pat+'.ignored')
    if pat=='acceptance':
        assert all(n in names for n in special)
        names=special+['private_f5_cargo']+[n for n in names if n not in special]
    for n in names:
        if n in ignored:st='ignoriert'
        elif n in ['while_the_interface_is_on_the_start_decides_by_where_the_cache_folder_resolves','a_member_named_in_another_form_of_a_letter_is_refused_where_the_file_system_takes_the_two_for_one']:st='ungeprüft'
        else:
            log=r/'raw'/(n+'.txt');sk=out/'skips'/(n+'.tsv')
            assert not log.exists()
            rc=run(orig if n=='documents_and_installer_stay_in_step' else h,n,['--nocapture' if n in special[4:] or n=='private_f5_cargo' else '--show-output'],log,sk)
            st='fehlgeschlagen' if rc or '1 passed; 0 failed' not in log.read_text(errors='replace') else 'ganz ausgelassen' if sk.exists() and '\tthe test not run' in sk.read_text() else 'teilweise ausgelassen' if sk.exists() else 'bestanden'
        with (out/('zusatz.tsv' if n=='private_f5_cargo' else 'suite.tsv')).open('a') as f:print(pat,n,st,sep='\t',file=f)
