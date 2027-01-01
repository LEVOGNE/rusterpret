import os, shutil, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, port, binary = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
api = len(sys.argv) > 5
L = Lock(root, work, [port], binary)
def tree(p):
    return sorted((str(x.relative_to(p)), x.stat().st_size if x.is_file() else -1) for x in p.rglob("*")) if p.exists() else None
def start(base, site, tag):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_"))}
    env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t")
    log = base / f"server-{tag}.txt"
    s = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=site, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
    dl = time.time() + 240
    while "\nhttp://" not in log.read_text():
        if s.poll() is not None or time.time() > dl: return s, log
        time.sleep(0.05)
    return s, log
def get():
    out = []; L.get(port, out); return out[0][:150]
names = ["<place>", "calls", "manifests", "shared", "no-target-specifications", "message-of-cargo.txt", "debug", "x86_64-unknown-linux-gnu", ".rustc_info.json", "CACHEDIR.TAG", "calls/<dead>.lock", "shared/marks-seen"]
names = names[:int(os.environ.get("ONLY", len(names)))]
for slot, name in enumerate(names):
    base = work / f"k{slot}"; site = L.lay(base)
    with open(site / "Cargo.toml", "a") as f: f.write("\n[profile.dev.package.b]\noverflow-checks = false\n")
    s, log = start(base, site, "first"); first = get(); L.stop(s)
    place = [p.parent for p in (base / "cache").rglob("calls")][0]
    outside = base / "outside"; outside.mkdir()
    (outside / "keep.txt").write_text("keep")
    target = place if name == "<place>" else place / name.replace("<dead>", "999991")
    filelike = name.endswith((".txt", ".json", ".TAG", ".lock", "marks-seen"))
    existed = target.exists()
    moved = base / "moved"
    if existed: shutil.move(str(target), str(moved))
    aim = outside / ("file.txt" if filelike else "dir")
    if filelike: aim.write_text("outside file\n")
    else: aim.mkdir()
    target.parent.mkdir(parents=True, exist_ok=True)
    if os.environ.get("KIND") == "other":
        (os.mkfifo(target) if filelike else target.write_text("a file"))
    else:
        os.symlink(aim, target)
    before_out, before_cache = tree(outside), tree(base / "cache")
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
    s, log = start(base, site, "linked")
    started = "http://" in log.read_text()
    a1 = get() if started else "no start: " + log.read_text()[-160:].replace("\n", " ")
    after_out, after_cache = tree(outside), tree(base / "cache")
    wrote_out = [x for x in (after_out or []) if x not in (before_out or [])]
    changed_cache = [x[0] for x in (after_cache or []) if x not in (before_cache or [])] + ["-" + x[0] for x in (before_cache or []) if x not in (after_cache or [])]
    islink = target.is_symlink()
    # recover without a restart
    if target.is_symlink() or target.is_fifo() or target.is_file(): target.unlink()
    if existed and not target.exists(): shutil.move(str(moved), str(target))
    a2 = get() if started and s.poll() is None else "-"
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
    a3 = get() if started and s.poll() is None else "-"
    L.stop(s)
    print(f"{name} as a link (was there: {existed}): first {first[:20]} | with the link: {a1.replace(str(base), 'B')[:170]} | written outside: {[w[0] for w in wrote_out][:5]} | cache changed: {len(changed_cache)} {[c.split('/crates/')[-1][-50:] for c in changed_cache[:4]]} | link still there {islink} | after removing it: {a2[:30]} | after a change of the manifest: {a3[:30]}", flush=True)
