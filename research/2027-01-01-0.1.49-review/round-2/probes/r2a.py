import os, sys, time, threading
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3]
L = Lock(root, work, [29022, 29023], binary)
base = work; site = L.lay(base)
(site / "c/src").mkdir(parents=True); (site / "c/Cargo.toml").write_text('[package]\nname = "c"\nversion = "0.1.0"\nedition = "2024"\n'); (site / "c/src/lib.rs").write_text("pub fn g() -> i32 {\n    100\n}\n")
H = "0123456789abcdef"
def many(n=6):
    out = {29022: [], 29023: []}
    ts = [threading.Thread(target=L.get, args=(p, out[p])) for p in (29022, 29023) for _ in range(n)]
    [t.start() for t in ts]; [t.join() for t in ts]
    return {p: sorted(set(v)) for p, v in out.items()}
a = L.start(base, site, 29022, tag="a"); b = L.start(base, site, 29023, tag="b")
print("no lock file beside the manifest at the start (rebuilt, first place):", many(), "lock written:", (site / "Cargo.lock").exists(), flush=True)
calls = L.calls(base); place = calls.parent; man = place / "manifests"
def d(folder, name):
    (folder / name).mkdir(parents=True, exist_ok=True); (folder / name / "x.txt").write_text("x")
planted = []
for pid in (a.pid, b.pid):
    for folder, name in [(calls, f"{pid}-900"), (man, f"{pid}-900"), (man, f"{H}-{pid}-900-paths")]:
        d(folder, name); planted.append(folder / name)
(calls / f"{a.pid}.lock-pending").write_text(""); (calls / f"{b.pid}.lock-pending").write_text("")
d(calls, "999-1"); d(man, "999-1"); (calls / "999.lock-pending").write_text("")
d(calls, "998-1"); (calls / "998.lock-pending").write_text(""); (calls / "998.lock").mkdir()
def state(): return [p.exists() for p in planted]
man_t = (site / "Cargo.toml").read_text()
steps = [("a path dependency added, lock stale (rebuilt, second place)", man_t + 'c = { path = "c" }\n', "pub fn run() -> i32 {\n    b::f() + c::g()\n}\n", "200 105"),
         ("the dependency taken out again, lock has one too many (third place)", man_t, "pub fn run() -> i32 {\n    b::f() + 1\n}\n", "200 6"),
         ("added again", man_t + 'c = { path = "c" }\n', "pub fn run() -> i32 {\n    b::f() + c::g() + 1\n}\n", "200 106"),
         ("lock file removed", None, None, "200 106"),
         ("lock file rewritten with a foreign line", "LOCK", None, "200 106")]
for label, manifest, page, expect in steps:
    if page: (site / "index.rs").write_text(page)
    if manifest == "LOCK": (site / "Cargo.lock").write_text((site / "Cargo.lock").read_text() + "\n")
    elif manifest: (site / "Cargo.toml").write_text(manifest)
    else: (site / "Cargo.lock").unlink()
    got = many()
    ok = all(v == [expect] for v in got.values())
    print(f"{label}: expected {expect}, seen {got} {'' if ok else 'DEVIATION'}; planted runs of the living: {state()}", flush=True)
c = L.start(base, site, 29024, tag="c"); out = []; L.get(29024, out)
print("a third server started:", out, "planted runs of the living A and B:", state(), "| 999-1 beside a lone pending:", (calls / "999-1").exists(), (man / "999-1").exists(), "| 998-1 beside pending and a lock that is a folder:", (calls / "998-1").exists())
print("pending files left:", sorted(p.name for p in calls.iterdir() if "pending" in p.name))
(site / "b/src/lib.rs").write_text("pub fn f() -> i32 {\n    7\n}\n")
print("after a change in b, A and B:", many(3))
links = [str(p.relative_to(base / "cache")) for p in (base / "cache").rglob("*") if p.is_symlink()]
print("links anywhere in the cache:", len(links), links[:5]); print("entries of the project folder:", sorted(p.name for p in place.iterdir()), "shared:", sorted(p.name for p in (place / "shared").iterdir()))
for s in (a, b, c): L.stop(s)
print("left in calls:", sorted(p.name for p in calls.iterdir()), "manifests:", sorted(p.name for p in man.iterdir()))
