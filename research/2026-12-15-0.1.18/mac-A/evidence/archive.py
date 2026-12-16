import hashlib, io, pathlib, shutil, sys, tarfile
from pathlib import PurePosixPath
src = pathlib.Path(sys.argv[1])
raw = src.read_bytes()
assert len(raw) == 6751012
assert hashlib.sha256(raw).hexdigest() == "100fb9d33a51769db73c41ce2fae3da9e2aa0abefd86ac726dcfe1d5909f38ff"
def validate(t):
    members = {}
    for m in t.getmembers():
        p = PurePosixPath(m.name)
        assert not p.is_absolute() and '..' not in p.parts and '\\' not in m.name and p not in members, m.name
        assert m.isfile() or m.isdir(), (m.name,m.type)
        members[p] = m
    for p in members:
        assert all(parent not in members or members[parent].isdir() for parent in p.parents), p
    return members
def unpack(t, members, root):
    root.mkdir()
    for p,m in members.items():
        dest = root.joinpath(*p.parts)
        if m.isdir():
            dest.mkdir(parents=True, exist_ok=True)
        else:
            dest.parent.mkdir(parents=True, exist_ok=True)
            with t.extractfile(m) as inp, dest.open('xb') as out:
                shutil.copyfileobj(inp, out)
            dest.chmod(0o600 | (m.mode & 0o155))
with tarfile.open(fileobj=io.BytesIO(raw)) as outer:
    om = validate(outer)
    assert set(map(str,om)) == {'candidate-1e15ff8.tar.gz','0.1.17-native-regressions.diff','probe-017.py'}
    nested = outer.extractfile(om[PurePosixPath('candidate-1e15ff8.tar.gz')]).read()
    with tarfile.open(fileobj=io.BytesIO(nested)) as inner:
        im = validate(inner)
        print('outer', len(om), len(raw), hashlib.sha256(raw).hexdigest())
        print('inner', len(im), len(nested), hashlib.sha256(nested).hexdigest())
        print('inner roots', sorted({p.parts[0] for p in im if p.parts}))
        unpack(outer,om,pathlib.Path('inputs'))
        unpack(inner,im,pathlib.Path('snapshot'))
