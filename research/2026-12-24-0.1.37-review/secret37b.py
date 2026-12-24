import os, signal, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from secret37 import Secret, TOKEN
s = Secret(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
base = s.work / "plain"; site = s.lay(base); cache = site / ".c"
server, log = s.start(base, site, cache, False)
r = []; s.get("/", r)
with open(site / "Cargo.toml", "a") as f: f.write("\n")
import threading; threading.Thread(target=s.get, args=("/", r), daemon=True).start()
found = s.snapshot(cache); s.stop(server, signal.SIGKILL)
print("left:", [str(p.relative_to(site)) for p in s.holding(cache)])
server, log = s.start(base, site, cache, False)
for path in [found.relative_to(site), Path(".c")]:
    got = []; s.get("/" + str(path), got)
    print(f"GET /{str(path)[:60]}...: {got[0][0]} {'TOKEN SHOWN' if TOKEN in str(got[0][1]) else 'no token'} {str(got[0][1])[:120]}")
s.stop(server, signal.SIGTERM)
print("left after the second run:", [str(p.relative_to(site)) for p in s.holding(cache)])
