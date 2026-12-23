from pathlib import Path
import tempfile, os, stat, fcntl, json, subprocess
root=Path(os.environ['TMPDIR']).resolve()
fixture=Path(tempfile.mkdtemp(prefix='apfs-914-',dir=root))
cache=fixture/'cache'
cache.mkdir(mode=0o700)
identity=cache.stat()
outside=fixture/'outside'
outside.mkdir()
(outside/'marker').write_bytes(b'kontrolle-914\n')
prefix=f'.rusterpret-removing-{os.getpid()}-'
def rem(name): return cache/(prefix+name)
for n in ('bare','free','busy'):
    rem(n).mkdir()
    (rem(n)/'data').write_bytes(n.encode())
(rem('free')/'lock').touch()
(rem('busy')/'in-use').touch()
rem('link').symlink_to(outside,target_is_directory=True)
def snap():
    entries={}
    for p in sorted(fixture.rglob('*')):
        st=p.lstat()
        value=os.readlink(p).replace(str(fixture),'<Fixture>') if p.is_symlink() else p.read_bytes().hex() if p.is_file() else None
        entries[str(p.relative_to(fixture))]=[st.st_mode,st.st_size,st.st_mtime_ns,value]
    return entries
before=snap()
log=[]
with (rem('busy')/'in-use').open('rb') as held:
    fcntl.flock(held,fcntl.LOCK_SH|fcntl.LOCK_NB)
    for args in ([],['prune','--dry-run'],['prune']):
        assert cache.resolve(strict=True)==cache and cache.parent==fixture and fixture.parent==root
        assert os.path.samestat(identity,cache.lstat()) and stat.S_ISDIR(cache.lstat().st_mode)
        r=subprocess.run([root/'src/target/debug/rusterpret','cache',*args],capture_output=True,text=True,env=dict(os.environ,RUSTERPRET_CACHE=str(cache)))
        after=snap()
        log.append(dict(args=args,exit=r.returncode,out=r.stdout.replace(str(cache),'<Cache>'),err=r.stderr,inventory=after))
        (root/'evidence/remnants.json').write_text(json.dumps(dict(before=before,runs=log),indent=2))
        print(r.stdout.replace(str(cache),'<Cache>'),r.stderr,r.returncode)
        assert r.returncode==0
        if args!=['prune']: assert before==after
        assert rem('link').name not in r.stdout
        assert r.stdout.count('left by a prune that was interrupted')==3
    assert {p for p in cache.iterdir()}=={rem('link'),rem('busy')}
    assert all(after[k]==v for k,v in before.items() if k in after and k!='cache')
