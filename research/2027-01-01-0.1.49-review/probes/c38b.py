import os, shutil, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary, port = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3], int(sys.argv[4])
L = Lock(root, work, [port], binary); site = L.lay(work)
with open(site / "Cargo.toml", "a") as f: f.write("\n[profile.dev.package.b]\noverflow-checks = false\n")
s = L.start(work, site, port); out = []; L.get(port, out)
calls = L.calls(work); place = calls.parent; man = place / "manifests"
print("first", out, sorted(p.name for p in calls.iterdir()), sorted(p.name for p in man.iterdir()))
outside = work / "outside"; outside.mkdir(); (outside / "keep.txt").write_text("k")
# 1 recovery
shutil.move(str(man), str(work / "moved")); os.symlink(outside, man)
with open(site / "Cargo.toml", "a") as f: f.write("\n")
out = []; L.get(port, out); print("manifests is a link:", out[0][:90])
man.unlink(); shutil.move(str(work / "moved"), str(man))
for wait in (0, 1, 3, 6):
    time.sleep(wait); out = []; L.get(port, out); print(f"  link removed, GET after a further {wait}s: {out[0][:60]}")
(site / "index.rs").write_text("pub fn run() -> i32 {\n    b::f() + 10\n}\n")
out = []; L.get(port, out); print("  after a change of index.rs only:", out[0][:60])
with open(site / "Cargo.toml", "a") as f: f.write("\n")
out = []; L.get(port, out); print("  after a change of Cargo.toml:", out[0][:60])
# 2 planted run folders of the living server
for n in range(0, 40):
    for folder in (calls, man):
        t = outside / f"{folder.name}-{n}"; t.mkdir(); (t / "keep.txt").write_text("k")
        try: os.symlink(t, folder / f"{s.pid}-{n}")
        except FileExistsError: pass
with open(site / "Cargo.toml", "a") as f: f.write("\n[profile.dev.package.b]\ndebug = false\n")
out = []; L.get(port, out); print("planted links <pid>-<n> in calls and manifests:", out[0][:200].replace(str(work), "W"))
new = sorted(str(p.relative_to(outside)) for p in outside.rglob("*") if p.name != "keep.txt" and not (p.is_dir() and p.parent == outside))
gone = [n for n in range(40) for f in ("calls", "manifests") if not (outside / f"{f}-{n}" / "keep.txt").exists()]
print("  written outside through them:", new[:12], "| removed outside:", gone[:8])
print("  links left:", len([p for p in list(calls.iterdir()) + list(man.iterdir()) if p.is_symlink()]), "of 80")
L.stop(s)
