import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from switch38 import *
s = Switch(sys.argv[1], sys.argv[2], [int(sys.argv[3])], sys.argv[4])
base = s.work / "api2"; site = s.lay(base, HEAD + OFF)
a = s.start(base, site, base / "cache", s.ports[0], api=True)
needle = "/srv/az5-runner"
for op, given in (("run", {"page": "/"}), ("run", {"page": "/p1"}), ("describe", {"page": "/"}), ("about", {}), ("pages", {})):
    t = s.api(s.ports[0], op, given)
    at = t.find(needle); inc = t.find("incremental")
    print(op, given, "PATH: " + t[max(0, at - 80):at + 160] if at >= 0 else "no path", "| incremental: " + t[max(0, inc - 100):inc + 60] if inc >= 0 else "")
(site / "l/src/lib.rs").write_text(LIB + "\npub fn broken() -> u8 {\n    \"text\"\n}\n")
t = s.api(s.ports[0], "run", {"page": "/"}); at = t.find(needle)
print("broken library:", "PATH: " + t[max(0, at - 80):at + 160] if at >= 0 else "no path", "incremental" in t)
print(sorted(str(p.relative_to(base / "cache")) for p in (base / "cache").rglob("locals/*")))
s.stop(a)
print("after stop:", sorted(str(p.relative_to(base / "cache")) for p in (base / "cache").rglob("locals/*")))
b = s.start(base, site, base / "cache", s.ports[0], api=True); s.api(s.ports[0], "run", {"page": "/p2"})
print("next server running:", sorted(str(p.relative_to(base / "cache")) for p in (base / "cache").rglob("locals/*")))
s.stop(b)
