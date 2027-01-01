import os, sys, time, fcntl
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3]
L = Lock(root, work, [29022, 29023], binary)
base = work; site = L.lay(base)
a = L.start(base, site, 29022, tag="a"); out = []; L.get(29022, out)
calls = L.calls(base); place = calls.parent; man = place / "manifests"
print("A", a.pid, out, sorted(p.name for p in calls.iterdir()), sorted(p.name for p in man.iterdir()) if man.exists() else None, flush=True)
outside = base / "outside"; (outside / "d").mkdir(parents=True); (outside / "d" / "keep.txt").write_text("k"); (outside / "f.lock").write_text("")
H, D = "0123456789abcdef", "54321"
def d(folder, name):
    (folder / name).mkdir(parents=True, exist_ok=True); (folder / name / "x.txt").write_text("x")
plan = {}
for folder in (calls, man):
    man.mkdir(exist_ok=True)
    for name, expect in [(f"{D}-3", "gone"), (f"{D}-", "edge"), (f"{D}-3x", "stays"), (f"{D}6-1", "stays"), (f"5432-1", "stays"), (f"{H}-{D}-3-paths", "gone"), (f"{H.upper()}-{D}-3-paths", "edge"),
                         (f"{H[:15]}-{D}-3-paths", "stays"), (f"{H}0-{D}-3-paths", "stays"), (f"{H}-{D}--paths", "edge"), (f"{H}-{D}-3-pathsx", "stays"), (f"{H}-{D}-3", "stays"), (f"{H}-{D}6-3-paths", "stays"),
                         (f"{a.pid}-77", "stays"), (f"{H}-{a.pid}-77-paths", "stays"), ("777-1", "stays"), ("888-1", "stays"), ("999-1", "stays"), ("-5", "edge"), (f"{H}--5-paths", "edge"), ("+54321-3", "stays"), (f" {D}-3", "stays"), (f"{D}-٣", "stays")]:
        d(folder, name); plan[(folder.name, name)] = expect
    (folder / f"{D}-4").write_text("file"); plan[(folder.name, f"{D}-4")] = "stays"
    os.symlink(outside / "d", folder / f"{D}-5"); plan[(folder.name, f"{D}-5")] = "stays"
    d(folder, f"{D}-6"); os.symlink(outside / "d", folder / f"{D}-6" / "in"); plan[(folder.name, f"{D}-6")] = "gone"
(calls / f"{D}.lock").write_text("")
os.symlink(outside / "f.lock", calls / "777.lock")
(calls / "888.lock").mkdir()
(calls / "999.lock-pending").write_text("")
(calls / ".lock").write_text("")
(calls / "4321.lock").write_text(""); held = open(calls / "4321.lock"); fcntl.flock(held, fcntl.LOCK_EX); d(calls, "4321-1"); plan[("calls", "4321-1")] = "stays"
b = L.start(base, site, 29023, tag="b")
early = sorted(p.name for p in calls.iterdir() if ".lock" in p.name)
d(calls, f"{b.pid}-900"); d(man, f"{H}-{b.pid}-900-paths")
out = []; L.get(29023, out)
print("B", b.pid, out, "locks right after the start of B:", early, flush=True)
for (folder, name), expect in plan.items():
    there = os.path.lexists(place / folder / name)
    seen = "stays" if there else "gone"
    flag = "" if expect == seen else ("EDGE removed" if expect == "edge" and seen == "gone" else ("edge kept" if expect == "edge" else "DEVIATION"))
    print(f"  {folder}/{name!r}: expected {expect}, seen {seen} {flag}")
print("own number planted after the start:", os.path.exists(calls / f"{b.pid}-900"), os.path.exists(man / f"{H}-{b.pid}-900-paths"))
print("locks now:", sorted(p.name for p in calls.iterdir() if ".lock" in p.name))
print("outside:", sorted(str(p.relative_to(outside)) for p in outside.rglob("*")))
out = []; L.get(29022, out); print("A again", out)
with open(site / "b/src/lib.rs", "w") as f: f.write("pub fn f() -> i32 {\n    6\n}\n")
out = []; L.get(29022, out); L.get(29023, out); print("after a change, A and B:", out)
L.stop(a); L.stop(b)
print("after both ended:", sorted(p.name for p in calls.iterdir())[:60])
