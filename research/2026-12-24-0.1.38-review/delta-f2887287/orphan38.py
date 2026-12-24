import os, signal, subprocess, sys, threading, time, urllib.request
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
root, work, port, binary, rounds = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4], int(sys.argv[5])
i = inst38.Inst(root, work, port, binary)
def workers(server):
    found = []
    for entry in Path("/proc").iterdir():
        if entry.name.isdigit():
            try:
                words = (entry / "cmdline").read_bytes().split(b"\0")
                if b"--worker" in words and os.readlink(entry / "exe").startswith(binary):
                    found.append(int(entry.name))
            except OSError:
                pass
    return found
for n in range(rounds):
    base = work / f"r{n}"
    site = i.lay(base, i.cases()["m off"])
    env = i.environment(base); env["RUSTERPRET_CACHE"] = str(base / "cache")
    log = base / "server.txt"
    with open(log, "w") as out:
        server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env)
    while "\nhttp://" not in log.read_text():
        time.sleep(0.05)
    delay = [0.0, 0.3, 0.8, 1.5, 3.0, 0.1, 0.5, 1.0, 2.0, 4.0][n % 10]
    asked = threading.Thread(target=lambda: i.served.__func__ and None, daemon=True)
    def ask():
        try:
            urllib.request.urlopen(f"http://127.0.0.1:{port}/?n=1", timeout=60).read()
        except Exception:
            pass
    threading.Thread(target=ask, daemon=True).start()
    time.sleep(delay)
    alive = workers(server)
    killed = time.time()
    os.kill(server.pid, signal.SIGKILL); server.wait()
    ends = {}
    deadline = time.time() + 40
    while time.time() < deadline and len(ends) < len(alive):
        for pid in alive:
            if pid not in ends and not Path(f"/proc/{pid}").exists():
                ends[pid] = time.time() - killed
        time.sleep(0.02)
    time.sleep(1)
    late = sorted((round(p.stat().st_mtime - killed, 2), str(p.relative_to(base / "cache")).split("/", 1)[1][:70]) for p in (base / "cache").rglob("*") if p.is_file() and p.stat().st_mtime > killed + 0.05)
    seeds = [name for _, name in late if "seed-" in name]
    kinds = sorted({name.split("/")[0] + ("/" + name.split("/")[2] if name.startswith("locals/") and name.count("/") > 1 else "") for _, name in late})
    print(f"killed {delay} s after the request: {len(alive)} analysis process(es), ended after {[round(v, 2) for v in ends.values()]} s ({len(alive) - len(ends)} still alive after 40 s); files written later: {len(late)} in {kinds}; seeds among them: {seeds}; latest {late[-1] if late else None}", flush=True)
    for pid in alive:
        if Path(f"/proc/{pid}").exists():
            os.kill(pid, signal.SIGKILL)
