import os, re, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
root, work, port, old, new = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4], sys.argv[5]
i = inst38.Inst(root, work, port, new)
def serve(binary, base, site, cache):
    env = i.environment(base); env["RUSTERPRET_CACHE"] = str(cache)
    log = base / f"server-{time.time_ns()}.txt"
    with open(log, "w") as out:
        server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
    while "\nhttp://" not in log.read_text():
        time.sleep(0.02)
    got = []
    for n in range(len(inst38.CALLS)):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/?n={n}", timeout=300) as reply:
                got.append((reply.status, reply.headers.get("X-Rusterpret-Steps"), reply.read()))
        except urllib.error.HTTPError as error:
            got.append((error.code, error.headers.get("X-Rusterpret-Steps"), re.sub(rb"thread '[^']*' \(\d+\)", b"thread", error.read())))
    os.killpg(server.pid, signal.SIGTERM); server.wait(30)
    text = log.read_text()
    return got, [int(m) for m in re.findall(r"prepared the dependencies of \S+ in (\d+) ms", text)]
for slot, name in enumerate(("uniform", "all off uniform", "uniform but opt levels differ")):
    base = work / f"u{slot}"
    site = i.lay(base, i.cases()[name])
    answers, times = {}, {"old": [], "new": []}
    for round in range(4):
        for tag, binary in (("old", old), ("new", new)):
            got, ms = serve(binary, base, site, base / f"cache-{tag}")
            answers[tag] = got
            if round: times[tag] += ms
    same = answers["old"] == answers["new"]
    shared = [str(p) for p in (base / "cache-new").rglob("shared")]
    print(f"{name}: status, steps and bodies of {len(inst38.CALLS)} calls the same: {same}; a folder named shared: {bool(shared)}; preparation at later starts in ms, 0.1.37 {sorted(times['old'])}, 0.1.38 {sorted(times['new'])}", flush=True)
    if not same:
        for n, (a, b) in enumerate(zip(answers["old"], answers["new"])):
            if a != b: print("   ", n, a[:2], b[:2])
