import json, os, shutil, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
root, work, port, binary = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
def lay(base, env_config=None, manifest=True):
    site = base / "site"; site.mkdir(parents=True)
    (site / "index.rs").write_text('pub fn run(x: i32) -> String {\n    format!("{} {}", x + 1, option_env!("SHOWN").unwrap_or("-"))\n}\n')
    (site / "big.rs").write_text("pub fn run() -> usize {\n    let table: [[u64; 512]; 512] = [[7; 512]; 512];\n    " + "\n    ".join(f"let v{i}: Vec<Vec<String>> = (0..3).map(|a| (0..3).map(|b| format!(\"{{a}}{{b}}{i}\")).collect()).collect();" for i in range(60)) + "\n    table.len() + " + " + ".join(f"v{i}.len()" for i in range(60)) + "\n}\n")
    if manifest:
        (site / "Cargo.toml").write_text('[package]\nname = "h5"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n')
        (site / "rust-toolchain.toml").write_text((root / "rust-toolchain.toml").read_text())
    if env_config:
        (site / ".cargo").mkdir(); (site / ".cargo/config.toml").write_text(env_config)
    (base / "home").mkdir()
    return site
def start(base, site, options, exe=binary, api=False, extra=None):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_"))}
    env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t"); env.update(extra or {})
    log = base / f"server-{time.time_ns()}.txt"
    server = subprocess.Popen([exe, "serve", ".", "--port", str(port), *options, *(["--api"] if api else [])], cwd=site, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
    deadline = time.time() + 240
    while "\nhttp://" not in log.read_text():
        if server.poll() is not None or time.time() > deadline: return server, log
        time.sleep(0.05)
    return server, log
def get(path):
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=120) as r: return f"{r.status} {r.read().decode()[:60]}"
    except urllib.error.HTTPError as e: return f"{e.code} {' '.join(e.read().decode().split())[:260]}"
    except Exception as e: return repr(e)[:80]
def stop(server):
    try: os.killpg(server.pid, signal.SIGTERM)
    except ProcessLookupError: pass
    server.wait(30)
def workers(server):
    out = subprocess.run(["pgrep", "-P", str(server.pid), "-a"], capture_output=True, text=True).stdout.splitlines()
    return [(int(l.split()[0]), " ".join(l.split()[1:3])[-60:]) for l in out]
def limit(pid):
    try: return [l for l in Path(f"/proc/{pid}/limits").read_text().splitlines() if "address space" in l][0].split()[3]
    except Exception: return "?"
# 1. sizes
for size in ("1024", "2048", "4096", "8192"):
    base = work / f"size{size}"; site = lay(base, manifest=False)
    server, log = start(base, site, ["--analysis-memory", size])
    answers = [get("/?x=1"), get("/big")]
    kids = workers(server)
    print(f"--analysis-memory {size}: page {answers[0][:70]} | big page {answers[1][:150]} | children {[(k[1][:40], limit(k[0])) for k in kids]}", flush=True)
    stop(server)
# 2. parent, pid, restart after a kill
base = work / "life"; site = lay(base, manifest=False)
server, log = start(base, site, ["--analysis-memory", "8192"])
first = get("/?x=1"); kids = workers(server)
exe = os.readlink(f"/proc/{kids[0][0]}/exe") if kids else "?"
os.kill(kids[0][0], signal.SIGKILL); time.sleep(0.5)
(site / "index.rs").write_text((site / "index.rs").read_text() + "\n")
second = get("/?x=2"); kids2 = workers(server)
print(f"child of the server: exe {os.path.basename(exe)}, limit {limit(kids[0][0]) if False else 'read above'}; after kill -9 of it: answer {second}, new child {[(k[1][:30], limit(k[0])) for k in kids2]}, first answer {first}")
stop(server)
# 3. exec fails: the program is removed after the start
base = work / "gone"; site = lay(base, manifest=False)
copy = base / "bin with space/ru ster\npret"; copy.parent.mkdir(parents=True); shutil.copy(binary, copy); copy.chmod(0o755)
server, log = start(base, site, ["--analysis-memory", "8192"], exe=str(copy))
a = get("/?x=1"); kids = workers(server)
print(f"program in a path with a space and a line break: answer {a}; child {[(k[1][-30:], limit(k[0])) for k in kids]}")
for k in kids: os.kill(k[0], signal.SIGKILL)
moved = copy.with_name("moved"); copy.rename(moved)
(site / "index.rs").write_text((site / "index.rs").read_text() + "\n")
st = time.time(); b = get("/?x=3"); took = time.time() - st
print(f"the program gone before the next analysis process: answer {b[:300]} after {took:.1f} s; server alive {server.poll() is None}")
moved.rename(copy); c = get("/?x=4"); print(f"the program back: {c}")
stop(server)
# 4. variables of [env] and of the environment in front of the shell
junk = work / "not-a-library.so"; junk.parent.mkdir(parents=True, exist_ok=True); junk.write_text("no library")
for label, options in (("without the option", []), ("with --analysis-memory 8192", ["--analysis-memory", "8192"])):
    base = work / ("env-" + label.split()[0]); site = lay(base, env_config=f'[env]\nSHOWN = "from-env"\nLD_PRELOAD = "{junk}"\nENV = "{junk}"\nBASH_ENV = "{junk}"\nIFS = "x"\nPATH = "/nonexistent"\n')
    server, log = start(base, site, options)
    a = get("/?x=1"); text = log.read_text()
    print(f"[env] SHOWN, LD_PRELOAD, ENV, BASH_ENV, IFS, PATH in the project, {label}: answer {a[:160]}; preload tried {text.count('cannot be preloaded')} times; started {'http://' in text}")
    stop(server)
# 5. refused limit and the interface
base = work / "refused"; site = lay(base, manifest=False)
env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}; env["RUSTERPRET_CACHE"] = str(base / "cache")
done = subprocess.run(["/bin/sh", "-c", f'ulimit -v 2097152 && exec "$@"', "sh", binary, "serve", ".", "--port", str(port), "--analysis-memory", "8192"], cwd=site, env=env, capture_output=True, text=True, timeout=60)
print(f"a limit above the hard limit of the caller: exit {done.returncode}; {(done.stdout + done.stderr).strip()[:260]}")
for bad in ("0", "1023", "1048577", "-1", "8192x", ""):
    done = subprocess.run([binary, "serve", ".", "--port", str(port), "--analysis-memory", bad], cwd=site, env=env, capture_output=True, text=True, timeout=30)
    print(f"--analysis-memory {bad!r}: exit {done.returncode} {(done.stderr or done.stdout).strip()[:60]}")
base = work / "api"; site = lay(base, manifest=False)
server, log = start(base, site, ["--analysis-memory", "1024"], api=True)
def call(op, given):
    req = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/{op}", data=json.dumps(given).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
    try: return urllib.request.urlopen(req, timeout=120).read().decode()
    except urllib.error.HTTPError as e: return f"{e.code} " + e.read().decode()
about = call("about", {}); run = call("run", {"page": "/big"})
print(f"behind the interface with 1024: about has analysis_memory_mib {json.loads(about).get('analysis_memory_mib')}; run of the big page: {' '.join(run.split())[:330]}; real path in it {'/srv/az5-runner' in run}")
stop(server)
