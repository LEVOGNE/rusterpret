import sys, re
from pathlib import Path
src = open(Path(__file__).parent / "native39.py").read()
exec(src[:src.index("# 1. trace")])
old = sys.argv[5]
for label, profile in (("differing (a off)", off), ("uniform", "")):
    out = {}
    for tag, b in (("0.1.38", old), ("candidate", binary)):
        s.binary = b
        base = work / f"time-{label[:4]}-{tag}"; site = s.lay(base, libs, calls, profile, edges)
        times = []
        for n in range(6):
            server = s.start(base, site); s.ask(1); s.stop(server)
            times += [int(x) for x in re.findall(r"prepared the dependencies of \S+ in (\d+) ms", s.log.read_text())][:1]
        out[tag] = sorted(times[1:])
    print(f"{label}: preparation at five later starts in ms, {out}", flush=True)
