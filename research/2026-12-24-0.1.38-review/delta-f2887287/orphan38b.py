import os, signal, subprocess, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
root, work, port, binary = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
i = inst38.Inst(root, work, port, binary)
base = work / "one"
site = i.lay(base, "")
env = i.environment(base); env["RUSTERPRET_CACHE"] = str(base / "cache")
def start():
    log = base / f"server-{time.time_ns()}.txt"
    out = open(log, "w")
    return subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env), log
server, log = start()
while "\nhttp://" not in log.read_text():
    time.sleep(0.05)
os.kill(server.pid, signal.SIGTERM); server.wait()
time.sleep(1)
seeds = lambda: sorted(p for p in (base / "cache").rglob("seed-*"))
print("seeds after a whole start:", len(seeds()))
for delay in (0.05, 0.1, 0.2, 0.3, 0.5, 0.8, 1.2, 2.0):
    for seed in seeds():
        seed.unlink()
    server, log = start()
    time.sleep(delay)
    killed = time.time()
    os.kill(server.pid, signal.SIGKILL); server.wait()
    time.sleep(8)
    found = [(round(p.stat().st_mtime - killed, 2), p.name[:40]) for p in seeds()]
    late = sorted((round(p.stat().st_mtime - killed, 2), str(p.relative_to(base / "cache")).split("/", 1)[1][:60]) for p in (base / "cache").rglob("*") if p.is_file() and p.stat().st_mtime > killed + 0.02)
    print(f"killed {delay} s after the start: seeds {found}; files written after the kill: {late[:4]}", flush=True)
