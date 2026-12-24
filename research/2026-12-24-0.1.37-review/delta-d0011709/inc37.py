import json, os, signal, subprocess, sys, threading, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from probe27 import Gate

SECRET = "SECRET-LINE-5151"


class Inc:
    def __init__(self, root, work, port, gate_port, binary):
        self.root, self.work, self.port, self.gate_port, self.binary = Path(root), Path(work).resolve(), port, gate_port, binary
        self.count = 0

    def lay(self, config, files):
        self.count += 1
        base = self.work / f"i{self.count}"
        site = base / "site"
        texts = {"Cargo.toml": '[package]\nname = "inc"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
                 "index.rs": 'pub fn run() -> String {\n    format!("{} {} {}", option_env!("X").unwrap_or("-"), cfg!(probe), b::f())\n}\n',
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() -> i32 {\n    1\n}\n",
                 ".cargo/config.toml": config}
        texts.update(files)
        for name, text in texts.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir()
        (base / "outside.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n')
        (base / "secret.txt").write_text(f"{SECRET} this is no toml {{\n")
        return base, site

    def start(self, base, site, armed, home_config=None, api=True):
        if home_config:
            (base / "home/config.toml").write_text(home_config)
        gate = Gate(self.gate_port, lambda text: None if armed["on"] and text.startswith("snapshot") else "go")
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t", RUSTERPRET_GATE=gate.address, RUSTERPRET_GATE_SNAPSHOT="1")
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None:
                raise SystemExit(log.read_text())
            time.sleep(0.05)
        return server, gate, log

    def run_page(self, results):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}/.rusterpret/api/run", data=json.dumps({"page": "/"}).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=300) as reply:
                body = json.loads(reply.read().decode())
                results.append(f"{body.get('status')} {body.get('body', '')}")
        except urllib.error.HTTPError as error:
            results.append(f"{error.code} {error.read().decode()}")

    def held(self, gate, patience=120):
        deadline = time.time() + patience
        while time.time() < deadline:
            with gate.lock:
                if gate.held:
                    return gate.held.pop(0)
            time.sleep(0.005)
        raise TimeoutError(gate.seen)

    def stop(self, server, gate):
        try:
            os.killpg(server.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        server.wait(30)
        gate.close()

    def case(self, label, config, files, swap, home_config=None, after=None):
        base, site = self.lay(config, files)
        armed = {"on": False}
        server, gate, log = self.start(base, site, armed, home_config)
        try:
            first = []
            self.run_page(first)
            armed["on"] = True
            with open(site / "Cargo.toml", "a") as file:
                file.write("\n")
            results = []
            asking = threading.Thread(target=self.run_page, args=(results,))
            asking.start()
            text, connection = self.held(gate)
            armed["on"] = False
            swap(base, site)
            connection.sendall(b"go\n")
            connection.close()
            if after:
                after(base, site)
            asking.join(300)
            third = []
            self.run_page(third)
        finally:
            self.stop(server, gate)
        shown = lambda r: " ".join(r[0].split())[:260] if r else "none"
        leaked = any(SECRET in r or r.startswith("200 false true") or r.startswith("200 true true") for r in results + third)
        print(f"{label}\n   before: {shown(first)}\n   during: {shown(results)}\n   next:   {shown(third)}\n   {'LEAK OR OUTSIDE VALUE' if leaked else 'nothing from outside'}".replace(str(base), "B"), flush=True)

    @staticmethod
    def back(base, site):
        deadline = time.time() + 60
        while time.time() < deadline:
            if any(SECRET in p.read_text(errors="replace") for p in (base / "cache").rglob("message-of-cargo.txt")):
                break
            time.sleep(0.001)
        os.remove(site / ".cargo/a.toml")
        (site / ".cargo/a.toml").write_text('[build]\nrustflags = ["--cfg", "inner"]\n')

    def run(self, only):
        link = lambda name, target: (lambda base, site: (os.remove(site / name), os.symlink(base / target, site / name)))
        cases = [
            ("control: nothing swapped", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: None, None, None),
            ("swapped for a link to valid TOML outside", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, link(".cargo/a.toml", "outside.toml"), None, None),
            ("swapped for a link to a file outside that is no TOML", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, link(".cargo/a.toml", "secret.txt"), None, None),
            ("link to non-TOML outside, swapped back once cargo failed", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, link(".cargo/a.toml", "secret.txt"), None, lambda b, s: Inc.back(b, s)),
            ("config.toml itself swapped for a link to a non-TOML file", '[build]\nrustflags = ["--cfg", "inner"]\n', {}, link(".cargo/config.toml", "secret.txt"), None, None),
            ("config.toml itself swapped for a link to TOML outside", '[build]\nrustflags = ["--cfg", "inner"]\n', {}, link(".cargo/config.toml", "outside.toml"), None, None),
            ("swapped for a hard link to the outside file", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: (os.remove(s / ".cargo/a.toml"), os.link(b / "outside.toml", s / ".cargo/a.toml")), None, None),
            ("hard link, outside name removed after cargo read", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: (os.remove(s / ".cargo/a.toml"), os.link(b / "outside.toml", s / ".cargo/a.toml")), None, lambda b, s: (time.sleep(0.15), os.remove(b / "outside.toml"))),
            ("optional include missing at the check, appears as a link", 'include = [{ path = "o.toml", optional = true }]\n', {}, lambda b, s: os.symlink(b / "outside.toml", s / ".cargo/o.toml"), None, None),
            ("optional include missing at the check, appears as a file", 'include = [{ path = "o.toml", optional = true }]\n', {}, lambda b, s: (s / ".cargo/o.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n'), None, None),
            ("content swapped for a wrapper", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: (s / ".cargo/a.toml").write_text('[build]\nrustc-wrapper = "/bin/false"\n'), None, None),
            ("content swapped for a linker of the host", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: (s / ".cargo/a.toml").write_text('[target.x86_64-unknown-linux-gnu]\nlinker = "/bin/false"\n'), None, None),
            ("content swapped for an include going out with ..", 'include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: (s / ".cargo/a.toml").write_text('include = ["../../outside.toml"]\n'), None, None),
            ("home includes a file inside, which includes outside with ..", "", {"inner.toml": 'include = ["../outside.toml"]\n'}, lambda b, s: None, 'include = ["../site/inner.toml"]\n', None),
            ("home includes a file inside, control", "", {"inner.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: None, 'include = ["../site/inner.toml"]\n', None),
            ("include through ./x/../ inside", 'include = ["./sub/../a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n', ".cargo/sub/k": ""}, lambda b, s: None, None, None),
            ("include through a linked folder inside", 'include = ["lnk/a.toml"]\n', {".cargo/real/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}, lambda b, s: None, None, None),
        ]
        for label, config, files, swap, home, after in cases:
            if only and not any(o in label for o in only):
                continue
            if label == "include through a linked folder inside":
                files = dict(files)
            try:
                if label == "include through a linked folder inside":
                    base, site = self.lay(config, files)
                    os.symlink("real", site / ".cargo/lnk")
                    armed = {"on": False}
                    server, gate, log = self.start(base, site, armed)
                    r = []
                    self.run_page(r)
                    self.stop(server, gate)
                    print(f"{label}\n   before: {' '.join(r[0].split())[:260]}", flush=True)
                    continue
                self.case(label, config, files, swap, home, after)
            except Exception as error:
                print(f"{label}: probe error {error!r}"[:400], flush=True)


if __name__ == "__main__":
    Inc(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]).run(sys.argv[6:])
