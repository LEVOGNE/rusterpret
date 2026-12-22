import fcntl, json, os, re, signal, subprocess, sys, threading, time, urllib.request, urllib.error
from pathlib import Path


class Bench:
    PAGE = "pub fn run(x: i32) -> i32 {\n    x + 1\n}\n"

    def __init__(self, work, binary, port):
        self.work, self.binary, self.port = Path(work).resolve(), binary, port

    def fake(self, base):
        folder = base / "fake"
        folder.mkdir(parents=True)
        real = subprocess.run(["sh", "-c", "command -v cargo"], capture_output=True, text=True).stdout.strip()
        script = f'''#!/bin/sh
mode=$(cat "{base}/mode")
echo "start $$ $(date +%s.%N) $mode $1 $2 $3" >> "{base}/calls"
case "$mode" in
  fail) echo "error: the fake cargo fails" >&2; echo "end $$ $(date +%s.%N)" >> "{base}/calls"; exit 1;;
  slow*) sleep "${{mode#slow}}";;
esac
"{real}" "$@"
code=$?
echo "end $$ $(date +%s.%N)" >> "{base}/calls"
exit $code
'''
        (folder / "cargo").write_text(script)
        os.chmod(folder / "cargo", 0o755)
        return folder

    def env(self, base, fake=None, cache=None):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(RUSTERPRET_TOKEN="t", RUSTERPRET_CACHE=str(cache or base / "cache"))
        if fake:
            env["PATH"] = f"{fake}:{env['PATH']}"
        return env

    def start(self, base, name, options, env, port=None):
        site = base / f"site-{name}"
        site.mkdir(parents=True, exist_ok=True)
        (site / "index.rs").write_text(self.PAGE)
        log = base / f"server-{name}.txt"
        out = open(log, "w")
        server = subprocess.Popen([self.binary, "serve", ".", "--port", str(port or self.port), *options], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        return server, log

    def up(self, server, log, patience=240):
        deadline = time.time() + patience
        while "http://" not in log.read_text():
            if server.poll() is not None or time.time() > deadline:
                raise SystemExit(f"no start: {log.read_text()[-500:]}")
            time.sleep(0.05)

    def get(self, port=None, x=1, timeout=400):
        begun = time.time()
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port or self.port}/?x={x}", timeout=timeout) as reply:
                return reply.status, reply.read().decode(), time.time() - begun
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode(), time.time() - begun
        except Exception as error:
            return 0, str(error), time.time() - begun

    def many(self, count, port=None):
        found = [None] * count
        def ask(slot):
            found[slot] = self.get(port, slot)
        threads = [threading.Thread(target=ask, args=(slot,)) for slot in range(count)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        return found

    @staticmethod
    def stop(server):
        try:
            os.killpg(server.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            server.wait(30)
        except subprocess.TimeoutExpired:
            os.killpg(server.pid, signal.SIGKILL)

    @staticmethod
    def overlap(calls):
        events = []
        for line in calls.read_text().splitlines():
            part = line.split()
            events.append((float(part[2]), 1 if part[0] == "start" else -1))
        level = most = 0
        for _, step in sorted(events):
            level += step
            most = max(most, level)
        starts = sum(1 for line in calls.read_text().splitlines() if line.startswith("start"))
        return starts, most

    @staticmethod
    def summed(found):
        kinds = {}
        for status, body, seconds in found:
            key = (status, re.sub(r"\d+ s", "N s", body.strip()[:110]))
            kinds.setdefault(key, []).append(seconds)
        return [(key, len(times), round(min(times), 1), round(max(times), 1)) for key, times in kinds.items()]

    def blocked(self, base, on):
        config = base / "above/.cargo/config.toml"
        config.parent.mkdir(parents=True, exist_ok=True)
        if on:
            config.write_text('include = ["more.toml"]\n')
        elif config.exists():
            config.unlink()

    @staticmethod
    def cargos(server):
        listed = subprocess.run(["ps", "-s", str(server.pid), "-o", "args="], capture_output=True, text=True).stdout.splitlines()
        return sum(1 for line in listed if "rusterpret-cargo" in line and line.startswith("/bin/sh"))

    def watched(self, server, work):
        most = [0]
        done = threading.Event()
        def watch():
            while not done.is_set():
                most[0] = max(most[0], self.cargos(server))
                time.sleep(0.05)
        thread = threading.Thread(target=watch)
        thread.start()
        try:
            found = work()
        finally:
            done.set()
            thread.join()
        return found, most[0]

    def shared(self, api):
        tag = "api" if api else "plain"
        base = self.work / f"shared-{tag}"
        self.blocked(base, True)
        options = ["--analysis-limit", "150"] + (["--api"] if api else [])
        server, log = self.start(base, "a", options, self.env(base, cache=base / "above/cache"))
        try:
            self.up(server, log)
            first, most = self.watched(server, lambda: self.many(50))
            print(f"[{tag}] 50 requests while the preparation is refused: {self.summed(first)}; cargo at once at most {most}")
            print(f"[{tag}] answers with a path: {sum(1 for _, body, _ in first if '/srv/' in body)}")
            self.blocked(base, False)
            second, most = self.watched(server, lambda: self.many(50))
            lines = log.read_text().count("preparing the standard library for interpretation")
            print(f"[{tag}] 50 requests once the obstacle is gone: {self.summed(second)}; cargo at once at most {most}; lines 'preparing' {lines}")
            third = self.many(10)
            print(f"[{tag}] 10 requests afterwards: {self.summed(third)}")
        finally:
            self.stop(server)

    def limited(self, api):
        tag = "api" if api else "plain"
        base = self.work / f"limited-{tag}"
        self.blocked(base, True)
        options = ["--analysis-limit", "3"] + (["--api"] if api else [])
        server, log = self.start(base, "a", options, self.env(base, cache=base / "above/cache"))
        try:
            self.up(server, log)
            self.blocked(base, False)
            (wave, second), most = self.watched(server, lambda: (self.many(20), self.many(20)))
            print(f"[{tag}] limit 3 s, the preparation runs: {self.summed(wave)}")
            print(f"[{tag}] body: {wave[0][1][:300]!r}")
            print(f"[{tag}] second wave at once: {self.summed(second)}; cargo at once at most {most}")
            deadline = time.time() + 300
            while time.time() < deadline:
                status, body, _ = self.get()
                if status == 200:
                    break
                time.sleep(1)
            print(f"[{tag}] healed: {status} {body!r}; 'preparing' lines {log.read_text().count('preparing the standard library for interpretation')}; paths in the bodies: {sum(1 for _, b, _ in wave + second if '/srv/' in b)}")
        finally:
            self.stop(server)

    def killed(self):
        base = self.work / "killed"
        self.blocked(base, True)
        server, log = self.start(base, "a", ["--analysis-limit", "60"], self.env(base, cache=base / "above/cache"))
        self.up(server, log)
        self.blocked(base, False)
        thread = threading.Thread(target=self.get)
        thread.start()
        time.sleep(4)
        session = str(server.pid)
        count = lambda: len(subprocess.run(["ps", "-s", session, "-o", "pid="], capture_output=True, text=True).stdout.split())
        before = count()
        os.kill(server.pid, signal.SIGKILL)
        thread.join()
        time.sleep(4)
        after = count()
        left = subprocess.run(["ps", "-s", session, "-o", "args="], capture_output=True, text=True).stdout
        print(f"[killed] processes of the server's session during the attempt: {before}; 4 s after SIGKILL of the server: {after} {left[:300]!r}")
        try:
            os.killpg(server.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass

    def locked(self, kinds):
        base = self.work / ("locked-" + "-".join(kinds))
        base.mkdir(parents=True)
        servers = []
        begun = time.time()
        for slot, kind in enumerate(kinds):
            options = ["--api"] if kind == "api" else []
            servers.append(self.start(base, f"{slot}{kind}", options, self.env(base), self.port + slot))
        try:
            for server, log in servers:
                self.up(server, log, 600)
            answers = [self.get(self.port + slot) for slot in range(len(kinds))]
            lines = [(log.read_text().count("preparing the standard library for interpretation"), log.read_text().count("waiting for another process")) for _, log in servers]
            folders = sorted(p.name for p in (base / "cache").iterdir())
            print(f"[locked {kinds}] up after {round(time.time() - begun, 1)} s; answers {[(a[0], a[1]) for a in answers]}; per server (preparing, waiting): {lines}; folders {folders}")
        finally:
            for server, _ in servers:
                self.stop(server)

    def held(self, api):
        tag = "api" if api else "plain"
        base = self.work / f"held-{tag}"
        base.mkdir(parents=True)
        probe, log = self.start(base, "probe", ["--api"] if api else [], self.env(base))
        self.up(probe, log, 600)
        self.stop(probe)
        folder = next(p for p in (base / "cache").iterdir() if (p / "ready").exists())
        (folder / "ready").unlink()
        holder = subprocess.Popen([sys.executable, "-I", "-c", f"import fcntl,time\nf=open({str(folder / 'lock')!r},'w')\nfcntl.flock(f,fcntl.LOCK_EX)\nprint('held',flush=True)\ntime.sleep(600)"], stdout=subprocess.PIPE)
        holder.stdout.readline()
        options = ["--cargo-limit", "3", "--analysis-limit", "20"] + (["--api"] if api else [])
        begun = time.time()
        server, log = self.start(base, "b", options, self.env(base))
        try:
            self.up(server, log)
            started = round(time.time() - begun, 1)
            first = self.get()
            print(f"[held {tag}] the lock is held by another process, --cargo-limit 3: started after {started} s; first answer {first[0]} in {round(first[2], 1)} s: {first[1][:330]!r}")
            print(f"[held {tag}] output: {[l[:260].replace(str(base), 'B') for l in log.read_text().splitlines() if l.startswith('rusterpret:')][:4]}")
            holder.kill()
            holder.wait()
            again = self.get()
            print(f"[held {tag}] after the holder died: {again[0]} {again[1][:60]!r} in {round(again[2], 1)} s")
        finally:
            holder.kill()
            self.stop(server)


if __name__ == "__main__":
    bench = Bench(sys.argv[1], sys.argv[2], int(sys.argv[3]))
    for what in sys.argv[4:]:
        if what == "shared":
            bench.shared(False); bench.shared(True)
        elif what == "limited":
            bench.limited(False); bench.limited(True)
        elif what == "killed":
            bench.killed()
        elif what.startswith("locked:"):
            bench.locked(what.split(":")[1].split(","))
        elif what == "held":
            bench.held(False); bench.held(True)
