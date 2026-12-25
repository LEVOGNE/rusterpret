import os, re, signal, subprocess, sys, time, json, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from miss38 import Small, M, USER
root, work, port, binary = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
class S(Small):
    extra = {}; api = False; trace = None
    def environment(self, base):
        env = super().environment(base); env.update(self.extra); env["RUSTERPRET_TOKEN"] = "t"; return env
    def start(self, base, site):
        log = base / f"server-{time.time_ns()}.txt"
        command = [self.binary, "serve", ".", "--port", str(self.port), *(["--api"] if self.api else [])]
        if self.trace:
            command = ["strace", "-f", "-qq", "-s", "300", "-o", str(self.trace), "-e", "trace=execve,openat,connect,rename,unlink,mkdir"] + command
        with open(log, "w") as out:
            server = subprocess.Popen(command, cwd=site, stdout=out, stderr=subprocess.STDOUT, env=self.environment(base), start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None: raise SystemExit(log.read_text())
            time.sleep(0.05)
        self.log = log
        return server
s = S(root, work, port, binary)
calls = ["m::dynamic(100u8).shown()", "a::use_it()", "b::use_it()"]
libs, edges = {"m": M, "a": USER, "b": USER}, {"a": ["m"], "b": ["m"]}
off = "\n[profile.dev.package.a]\noverflow-checks = false\n"
def tool(base, name):
    script = base / name; script.write_text(f'#!/bin/sh\ntouch "{base}/{name}-ran"\nexec "$@"\n'); script.chmod(0o755); return script
# 1. trace
base = work / "trace"; site = s.lay(base, libs, calls, off, edges)
S.trace = base / "trace.txt"
server = s.start(base, site); got = s.ask(3); s.stop(server); S.trace = None
execs, writes, connects = {}, set(), []
dry = set()
for line in (base / "trace.txt").read_text().splitlines():
    pid = line.split()[0]
    m = re.search(r'execve\("([^"]+)", \[(.*?)\]', line)
    if m and " = 0" in line:
        args = m.group(2)
        if "/cargo" in m.group(1) and '"build"' in args: dry.add(pid)
        kind = os.path.basename(m.group(1)) + (" --worker" if "--worker" in args else "") + (" (print or version)" if ("--print" in args or '"-vV"' in args) and "rustc" in m.group(1) else "")
        execs[kind] = execs.get(kind, 0) + 1
    m = re.search(r'openat\(AT_FDCWD, "([^"]+)", ([A-Z_|]+)', line)
    if m and ("O_WRONLY" in m.group(2) or "O_RDWR" in m.group(2) or "O_CREAT" in m.group(2)) and "ENOENT" not in line:
        path = m.group(1)
        if not path.startswith(str(base / "cache")) and not path.startswith("/dev/") and not path.startswith("/proc/"):
            writes.add(path.replace(str(base), "B"))
    if "connect(" in line and "AF_INET" in line: connects.append(line.split("connect(")[1][:80])
print("answers:", got); print("programs started:", execs); print("files opened for writing outside the cache:", sorted(writes)[:12]); print("connections:", connects[:5])
print("left under calls:", sorted(str(p.relative_to(base / 'cache')).split('/', 3)[-1] for p in (base / "cache").rglob("calls/*")))
# 2. tools of the configuration and a build script
for label, make in (
    ("build script in a", lambda b, st: (st / "a/build.rs").write_text(f'fn main() {{\n    std::fs::write("{b}/build-ran", "x").unwrap();\n}}\n')),
    ("rustc-wrapper in the configuration", lambda b, st: ((st / ".cargo").mkdir(), (st / ".cargo/config.toml").write_text(f'[build]\nrustc-wrapper = "{tool(b, "wrap")}"\nrustc-workspace-wrapper = "{tool(b, "wswrap")}"\n'))),
    ("rustc and rustdoc in the configuration", lambda b, st: ((st / ".cargo").mkdir(), (st / ".cargo/config.toml").write_text(f'[build]\nrustc = "{tool(b, "rustc")}"\nrustdoc = "{tool(b, "rustdoc")}"\n'))),
    ("linker and runner in the configuration", lambda b, st: ((st / ".cargo").mkdir(), (st / ".cargo/config.toml").write_text(f'[target.x86_64-unknown-linux-gnu]\nlinker = "{tool(b, "linker")}"\nrunner = "{tool(b, "runner")}"\n'))),
    ("[env] RUSTC_WRAPPER forced", lambda b, st: ((st / ".cargo").mkdir(), (st / ".cargo/config.toml").write_text(f'[env]\nRUSTC_WRAPPER = {{ value = "{tool(b, "envwrap")}", force = true }}\nRUSTC = {{ value = "{tool(b, "envrustc")}", force = true }}\n'))),
    ("[env] RUSTERPRET_CALLS_MARKS", lambda b, st: ((st / ".cargo").mkdir(), (st / ".cargo/config.toml").write_text(f'[env]\nRUSTERPRET_CALLS_MARKS = {{ value = "{b}/planted-marks", force = true }}\nRUSTERPRET_CALLS_SEEN = {{ value = "{b}/planted-seen", force = true }}\n'))),
    ("a cdylib and bin beside the lib of m", lambda b, st: (open(st / "m/Cargo.toml", "a").write('\n[lib]\ncrate-type = ["rlib", "cdylib"]\n'), None)),
):
    for api in (False, True):
        base = work / (label.replace(" ", "-")[:30] + ("-api" if api else "")); site = s.lay(base, libs, calls, off, edges); make(base, site)
        S.api = api
        server = s.start(base, site)
        if api:
            req = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/run", data=json.dumps({"page": "/"}).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
            try: answer = json.loads(urllib.request.urlopen(req, timeout=300).read()); answer = f"{answer['status']} {' '.join(answer['body'].split())}"
            except urllib.error.HTTPError as e: answer = f"{e.code} {e.read().decode()}"
        else:
            answer = s.ask(1)[0]
        s.stop(server); S.api = False
        ran = sorted(p.name for p in base.glob("*-ran")) + sorted(p.name for p in base.glob("planted-*"))
        path = str(work.parent.parent) in answer
        print(f"{label}{' --api' if api else ''}: ran or planted {ran}; path in the answer {path if api else '-'}; {answer[:230]}", flush=True)
# 3. names in the environment of the server
base = work / "serverenv"; site = s.lay(base, libs, calls, off, edges)
S.extra = {"RUSTERPRET_CALLS_MARKS": str(base / "env-marks"), "RUSTERPRET_CALLS_SEEN": str(base / "env-seen")}
native = s.native(base, site); server = s.start(base, site); got = s.ask(3); s.stop(server); S.extra = {}
print(f"RUSTERPRET_CALLS_MARKS and _SEEN in the environment of the server: cargo run {native}, served {got}, files made {[p.name for p in base.glob('env-*')]}")
