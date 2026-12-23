import fcntl, os, sys, threading
from pathlib import Path
sys.path.insert(0, ".")
from prune35 import Prune
p = Prune(sys.argv[1], sys.argv[2])
b = p.fresh(); c = b / "cache"
R = ".rusterpret-removing-"
p.shelf(c, R + "123-0.1.36-2-a")
p.shelf(c, R + "123-x", marker=None)
p.shelf(c, R + "abc-0.1.36-2-a")
p.shelf(c, R + "123-")
p.shelf(c, R + "-0.1.36-2-a")
p.shelf(c, "rusterpret-removing-123-0.1.36-2-a")
p.shelf(c, ".rusterpret-removing123-x")
p.shelf(c, R + "9-0.1.35-2-own")
(c / (R + "5-file")).write_text("a file")
(b / "outside/real").mkdir(); (b / "outside/real/keep.txt").write_text("must stay")
(c / (R + "6-link")).symlink_to(b / "outside/real")
inner = p.shelf(c, R + "7-innerlink"); (inner / "out").symlink_to(b / "outside")
held = p.shelf(c, R + "8-held"); h = open(held / "in-use", "w"); fcntl.flock(h, fcntl.LOCK_SH)
fifo = p.shelf(c, R + "10-fifo"); os.mkfifo(fifo / "in-use")
linked = p.shelf(c, R + "11-locklink"); (linked / "lock").symlink_to(b / "outside/keep.txt")
p.shelf(c / "deeper", R + "12-nested")
def state():
    return {str(x.relative_to(c)): (x.lstat().st_mode, x.lstat().st_size, x.lstat().st_mtime_ns) for x in sorted(c.rglob("*"))}
before = state()
for args in ([], ["prune", "--dry-run"]):
    code, text = p.call(c, *args, timeout=15)
    print(f"cache {' '.join(args)}: exit {code}; unchanged {state() == before}\n   " + str(text).replace(str(b), "B").replace("\n", "\n   ")[:1500])
code, text = p.call(c, "prune", timeout=15)
left = sorted(x.name for x in c.iterdir())
print(f"cache prune: exit {code}\n   " + str(text).replace(str(b), "B").replace("\n", "\n   ")[:1500])
print("left:", left)
want_gone = [R + "123-0.1.36-2-a", R + "123-x", R + "9-0.1.35-2-own", R + "7-innerlink"]
want_kept = [R + "abc-0.1.36-2-a", R + "123-", R + "-0.1.36-2-a", "rusterpret-removing-123-0.1.36-2-a", ".rusterpret-removing123-x", R + "5-file", R + "6-link", R + "8-held", R + "10-fifo", R + "11-locklink", "deeper"]
print("removed as expected:", all(n not in left for n in want_gone), "| kept as expected:", [n for n in want_kept if n not in left] or "all", "| outside untouched:", (b / "outside/keep.txt").read_text() == "must stay" and (b / "outside/real/keep.txt").exists(), "| nested untouched:", (c / "deeper" / (R + "12-nested")).exists())
h.close()
for run in range(3):
    b = p.fresh(); c = b / "cache"
    for n in range(12):
        p.shelf(c, R + f"{n}-0.1.36-2-r{n:02}", files=400)
    for n in range(12):
        p.shelf(c, f"0.1.36-2-s{n:02}", files=400)
    out = []
    ts = [threading.Thread(target=lambda: out.append(p.call(c, "prune", timeout=120))) for _ in range(4)]
    [t.start() for t in ts]; [t.join() for t in ts]
    lines = [l for _, t in out for l in str(t).splitlines()]
    print(f"run {run}: exits {[x for x, _ in out]}; removed {sum(l.startswith('removed') for l in lines)}, gone {sum(l.startswith('gone') for l in lines)}, kept {sum(l.startswith('kept') for l in lines)}, not removed {[l[:120] for l in lines if l.startswith('not removed')][:3]}; left {sorted(x.name for x in c.iterdir())}")
