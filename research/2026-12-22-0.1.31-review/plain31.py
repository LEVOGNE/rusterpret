import sys, json, re, difflib
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from causes31 import Causes
c = Causes(sys.argv[1], sys.argv[2], 29025, [["0.1.30", sys.argv[3]], ["0.1.31", sys.argv[4]]])
cases = c.cases()
for name in sys.argv[5:]:
    a, la, pa = c.one(name, cases[name], "0.1.31", sys.argv[4], False)
    b, lb, pb = c.one(name, cases[name], "0.1.30", sys.argv[3], False)
    x = json.dumps(a).replace(str(pa.work), "W").replace("0.1.31", "V"); y = json.dumps(b).replace(str(pb.work), "W").replace("0.1.30", "V")
    sm = difflib.SequenceMatcher(None, x, y, autojunk=False)
    print(name, [(x[i1:i2][:80], y[j1:j2][:80]) for t, i1, i2, j1, j2 in sm.get_opcodes() if t != "equal"][:5])
    f = lambda text, p, v: [re.sub(r" in \d+ ms|Steps=\d+|127\.0\.0\.1:\d+|\(\d+\)", "", l).replace(str(p.work), "W").replace(v, "V") for l in text.splitlines()]
    d = [l for l in difflib.unified_diff(f(la, pa, "0.1.31"), f(lb, pb, "0.1.30"), lineterm="", n=0) if l[:1] in "+-" and l[:3] not in ("+++", "---")]
    print("   log:", d[:4])
