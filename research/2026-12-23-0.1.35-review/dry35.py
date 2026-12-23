import os, sys
from pathlib import Path
sys.path.insert(0, ".")
from prune35 import Prune
p = Prune(sys.argv[1], sys.argv[2])
b = p.fresh(); c = b / "cache"
p.shelf(c, "0.1.36-2-ready"); p.shelf(c, "0.1.36-2-lock", marker="lock"); p.shelf(c, "0.1.34-2-old"); p.shelf(c, "0.1.35-2-own")
def state():
    found = {}
    for path in sorted(c.rglob("*")):
        st = path.lstat()
        found[str(path.relative_to(c))] = (st.st_mode, st.st_size, st.st_mtime_ns, st.st_ino)
    for path in [c, *[x for x in c.iterdir()]]:
        found["dir:" + path.name] = path.lstat().st_mtime_ns
    return found
before = state()
for args in ([], ["prune", "--dry-run"], ["prune", "--all", "--dry-run"], ["prune", "--dry-run", "--all"]):
    code, text = p.call(c, *args)
    print(f"cache {' '.join(args)}: exit {code}; unchanged: {state() == before}; {text.replace(str(b), 'B').replace(chr(10), ' | ')[:230]}")
code, text = p.call(c, "prune", "--all")
print("prune --all:", code, sorted(x.name for x in c.iterdir()))
