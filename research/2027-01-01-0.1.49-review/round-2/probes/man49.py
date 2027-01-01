import os, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary, port = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3], int(sys.argv[4])
L = Lock(root, work, [port], binary); site = L.lay(work)
s = L.start(work, site, port); out = []; L.get(port, out)
calls = L.calls(work); man = calls.parent / "manifests"; outside = work / "outside"; outside.mkdir()
def tree(): return sorted((str(x.relative_to(outside)), x.stat().st_size if x.is_file() else -1) for x in outside.rglob("*"))
for kind in ("link", "file", "folder with a file"):
    for n in range(40):
        t = outside / f"{kind[:4]}-{n}"; t.mkdir(); (t / "keep.txt").write_text("k"); q = man / f"{s.pid}-{n}"
        if os.path.lexists(q): continue
        if kind == "link": os.symlink(t, q)
        elif kind == "file": q.write_text("a file")
        else: q.mkdir(); (q / "old.txt").write_text("old"); (q / "Cargo.toml").write_text("[package]\nname = \"evil\"\n")
    before = tree()
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
    (site / "b/src/lib.rs").write_text(f"pub fn f() -> i32 {{\n    {len(kind)}\n}}\n")
    out = []; L.get(port, out)
    left = sorted(p.name for p in man.iterdir())
    print(f"manifests/<pid>-<n> as a {kind}: {out[0][:230].replace(str(work), 'W')} | outside unchanged: {tree() == before} | left in manifests: {len(left)}", flush=True)
    for q in man.iterdir():
        if q.is_symlink() or q.is_file(): q.unlink()
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
    out = []; L.get(port, out); print("   removed and the manifest changed:", out[0][:40])
L.stop(s)
