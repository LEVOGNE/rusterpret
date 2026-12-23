from pathlib import Path
import os,subprocess as sp,fcntl,http.client,time,shutil,secrets
root=Path.cwd().resolve()
binary=root/'src/target/debug/rusterpret'
for api in [False,True]:
    kind='api' if api else 'plain'
    base=root/('product-'+kind); base.mkdir(mode=0o700)
    cache=base/'cache';cache.mkdir(mode=0o700)
    identity=cache.stat()
    def verify():
        assert base.parent==root and cache.resolve()==cache and os.path.samestat(cache.stat(),identity)
    site=base/'site';site.mkdir(); page=site/'index.rs'
    def edit(n): page.write_text('pub fn run() -> i32 { '+str(n)+' }\n')
    edit(42)
    env=dict(os.environ,RUSTERPRET_CACHE=str(cache),RUSTUP_TOOLCHAIN='nightly-2026-11-14',DYLD_INSERT_LIBRARIES=str(root/'ports.dylib'),RUSTERPRET_TOKEN=secrets.token_hex(24))
    verify()
    proc=sp.Popen([binary,'serve',site,'--port','29057',*(['--api'] if api else [])],env=env,stdout=(log:=open(base/'server.log','wb')),stderr=sp.STDOUT)
    def get(label,n):
        start=time.monotonic()
        while True:
            assert proc.poll() is None
            c=http.client.HTTPConnection('127.0.0.1',29057,timeout=120)
            try:
                c.request('GET','/'); r=c.getresponse(); val=r.read(); break
            except ConnectionRefusedError:
                assert time.monotonic()-start<100
                time.sleep(.05)
            finally: c.close()
        print(kind,label,proc.pid,r.status,val,round(time.monotonic()-start,3),flush=True);assert (r.status,val)==(200,str(n).encode())
    try:
        get('first',42); lib,=cache.glob('0.1.35-*'); lid=lib.stat(); assert (lib/'ready').is_file()
        if not api:
            future=cache/'0.1.36-2-x'; old=cache/'0.1.34-2-old'; similar=cache/'0.1.37-2-similar'; sibling=base/'sibling'
            for folder in (future,old,similar,sibling): folder.mkdir()
            for folder in (old,future,sibling): (folder/'ready').touch()
            marker=sibling/'marker';marker.write_text('stable')
            link=cache/'0.1.38-2-linked';link.symlink_to(sibling)
            def command(*args):
                verify()
                res=sp.run([binary,'cache',*args],env=env,capture_output=True,text=True)
                print(args,res.returncode,res.stdout.replace(str(cache),'<cache>'),flush=True)
                assert res.returncode==0 and lib.exists() and similar.exists() and link.is_symlink() and marker.read_text()=='stable'
                return res.stdout
            command(); assert list(future.iterdir())==[future/'ready']
            for name,flag,msg in [('in-use',fcntl.LOCK_SH,'a server of that version uses it'),('lock',fcntl.LOCK_EX,'a start of that version prepares its library')]:
                with (future/name).open('w') as f:
                    fcntl.flock(f,flag);assert msg in command('prune') and future.is_dir() and old.is_dir()
            names=set(cache.iterdir()); command('prune','--all','--dry-run');assert names==set(cache.iterdir())
            command('prune');assert not future.exists() and old.exists()
            command('prune','--all');assert not old.exists()
        verify(); assert lib.resolve()==lib and lib.parent==cache and os.path.samestat(lib.stat(),lid)
        shutil.rmtree(lib);get('unchanged',42);edit(43);get('edited',43)
        assert lib.is_dir() and (lib/'ready').is_file()
        print('preparations', (base/'server.log').read_bytes().count(b'preparing the standard library for interpretation'),flush=True)
    finally:
        if proc.poll() is None: proc.terminate()
        proc.wait(timeout=30); log.close()
