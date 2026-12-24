import sys, threading, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
l = Lock(sys.argv[1], sys.argv[2], [], sys.argv[4])
ports = [int(p) for p in sys.argv[3].split(",")]
base = l.work / "many"; site = l.lay(base)
s = l.start(base, site, ports[0], None, "warm"); r = []; l.get(ports[0], r); l.stop(s); print("warm", r, flush=True)
for round in range(4):
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
    servers = []
    starters = [threading.Thread(target=lambda p=p: servers.append(l.start(base, site, p, None, f"r{round}-{p}"))) for p in ports]
    for t in starters: t.start()
    for t in starters: t.join()
    answers = []
    asks = [threading.Thread(target=l.get, args=(p, answers)) for p in ports]
    for t in asks: t.start()
    for t in asks: t.join(300)
    for s in servers: l.stop(s)
    calls = l.calls(base)
    print(f"round {round}: {sorted(answers)}; left in calls: {sorted(p.name for p in calls.iterdir())}", flush=True)
