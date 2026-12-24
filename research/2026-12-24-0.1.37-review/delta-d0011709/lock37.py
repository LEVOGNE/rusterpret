import fcntl, os, signal, subprocess, sys, threading, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from probe27 import Gate


class Lock:
    def __init__(self, root, work, ports, binary):
        self.root, self.work, self.ports, self.binary = Path(root), Path(work).resolve(), ports, binary

    def lay(self, base):
        site = base / "site"
        texts = {"Cargo.toml": '[package]\nname = "lk"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
                 "index.rs": "pub fn run() -> i32 {\n    b::f()\n}\n", "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() -> i32 {\n    5\n}\n",
                 ".cargo/config.toml": '[registries.mine]\nindex = "sparse+https://example.invalid/i/"\ntoken = "TOKEN-LOCK"\n'}
        for name, text in texts.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir(exist_ok=True)
        return site

    def start(self, base, site, port, gate=None, tag="a"):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"))
        if gate:
            env["RUSTERPRET_GATE"] = gate.address
        log = base / f"server-{tag}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None:
                raise SystemExit(log.read_text())
            time.sleep(0.05)
        return server

    def get(self, port, out):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/", timeout=300) as reply:
                out.append(f"{reply.status} {reply.read().decode()}")
        except urllib.error.HTTPError as error:
            out.append(f"{error.code} {' '.join(error.read().decode().split())[:200]}")

    @staticmethod
    def stop(server):
        try:
            os.killpg(server.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        server.wait(30)

    def calls(self, base):
        found = list((base / "cache").rglob("calls"))
        return found[0] if found else None

    def run(self):
        base = self.work / "live"
        site = self.lay(base)
        armed = {"on": False}
        gate = Gate(self.ports[2], lambda text: None if armed["on"] and text.startswith("checking") else "go")
        a = self.start(base, site, self.ports[0], gate, "a")
        first = []
        self.get(self.ports[0], first)
        armed["on"] = True
        with open(site / "Cargo.toml", "a") as file:
            file.write("\n")
        held_reply = []
        asking = threading.Thread(target=self.get, args=(self.ports[0], held_reply))
        asking.start()
        deadline = time.time() + 120
        while not gate.held and time.time() < deadline:
            time.sleep(0.01)
        armed["on"] = False
        calls = self.calls(base)
        before = sorted(p.name for p in calls.iterdir())
        b = self.start(base, site, self.ports[1], None, "b")
        second = []
        with open(site / "index.rs", "a") as file:
            file.write("\n")
        self.get(self.ports[1], second)
        with open(site / "Cargo.toml", "a") as file:
            file.write("\n")
        third = []
        self.get(self.ports[1], third)
        after = sorted(p.name for p in calls.iterdir())
        text, connection = gate.held.pop(0)
        connection.sendall(b"go\n")
        connection.close()
        asking.join(300)
        self.stop(b)
        self.stop(a)
        gate.close()
        own = [n for n in before if n.startswith(f"{a.pid}-")]
        print(f"A held at checking, B (same project, same cache) prepares twice:\n   A's runs before {own}, after B: {[n for n in after if n in own]}\n   B answers {second} {third}; A after release {held_reply} (first {first})")

        base = self.work / "fake"
        site = self.lay(base)
        s = self.start(base, site, self.ports[0], None, "s")
        r = []
        self.get(self.ports[0], r)
        self.stop(s)
        calls = self.calls(base)
        sleeper = subprocess.Popen(["sleep", "600"])
        holder = subprocess.Popen(["python3", "-I", "-c", "import fcntl,sys,time; f=open(sys.argv[1],'w'); fcntl.flock(f, fcntl.LOCK_EX); print('locked', flush=True); time.sleep(600)", str(calls / f"{sleeper.pid}.lock")], stdout=subprocess.PIPE, text=True)
        holder.stdout.readline()
        plan = {
            "dead lock with a run": ("999991", True),
            "lock held by a living process": (str(sleeper.pid), None),
            "run without a lock file": ("999992", False),
        }
        for name, (number, lock) in plan.items():
            run = calls / f"{number}-3"
            run.mkdir()
            (run / "snapshot.toml").write_text("token = \"TOKEN-LOCK\"\n")
            if lock:
                (calls / f"{number}.lock").write_text("")
        (base / "outside").mkdir()
        (base / "outside/keep").write_text("keep")
        (calls / "999993.lock").write_text("")
        os.symlink(base / "outside", calls / "999993-1")
        os.symlink(base / "outside/keep", calls / "999994.lock")
        (calls / "999994-1").mkdir()
        os.mkfifo(calls / "999995.lock")
        (calls / "999995-1").mkdir()
        (calls / "x.lock").write_text("")
        (calls / "x-1").mkdir()
        s = self.start(base, site, self.ports[0], None, "s2")
        with open(site / "Cargo.toml", "a") as file:
            file.write("\n")
        r2 = []
        done = threading.Thread(target=self.get, args=(self.ports[0], r2))
        done.start()
        done.join(120)
        self.stop(s)
        left = sorted(p.name for p in calls.iterdir())
        print(f"start after planted entries: answer {r2 or 'NO ANSWER (hang)'}\n   left: {left}\n   outside kept: {(base / 'outside/keep').exists()}")
        holder.kill(); sleeper.kill(); holder.wait(); sleeper.wait()


if __name__ == "__main__":
    Lock(sys.argv[1], sys.argv[2], [int(p) for p in sys.argv[3:6]], sys.argv[6]).run()
