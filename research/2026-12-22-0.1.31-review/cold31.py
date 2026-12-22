import json, os, re, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path


class Cold:
    def __init__(self, work, port):
        self.work, self.port = Path(work).resolve(), port

    def call(self, target, data=None):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{target}", data=json.dumps(data).encode() if data is not None else None, headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=120) as reply:
                return reply.status, dict(reply.getheaders()), reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, dict(error.headers), error.read().decode()
        except Exception as error:
            return 0, {}, str(error)

    def lay(self, case, base):
        site, sub = base / "site", base / "above/sub"
        site.mkdir(parents=True)
        (site / "index.rs").write_text("pub fn run(x: i32) -> i32 {\n    x\n}\n")
        (sub / ".cargo").mkdir(parents=True)
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(RUSTERPRET_TOKEN="t", RUSTERPRET_CACHE=str(sub / "cache"))
        options = []
        config = sub / ".cargo/config.toml"
        if case == "include above":
            config.write_text('include = ["more.toml"]\n')
        elif case == "unreadable above":
            config.write_text("[broken\n")
        elif case == "pipe above":
            os.mkfifo(config)
        elif case == "large above":
            config.write_text("# pad\n" * 4_000_000)
        elif case == "setting above":
            config.write_text('[build]\nrustflags = ["-Ctarget-cpu=native"]\n')
        elif case == "include in the home":
            home = base / "home"
            (home / ".cargo").mkdir(parents=True)
            (home / ".cargo/config.toml").write_text('include = ["more.toml"]\n')
            real = os.path.expanduser("~")
            env.update(HOME=str(home), RUSTUP_HOME=real + "/.rustup")
            del env["RUSTERPRET_CACHE"]
        elif case == "cargo hangs":
            fake = base / "fake"
            fake.mkdir()
            (fake / "cargo").write_text("#!/bin/sh\nsleep 30\n")
            os.chmod(fake / "cargo", 0o755)
            env["PATH"] = f"{fake}:{env['PATH']}"
            options = ["--cargo-limit", "2"]
        elif case == "cache folder read only":
            (sub / "cache").mkdir()
            os.chmod(sub / "cache", 0o555)
        return site, env, options

    def run(self, cases, binaries):
        home = os.path.expanduser("~")
        for case in cases:
            for tag, binary in binaries:
                for api in (True, False):
                    base = self.work / f"{re.sub('[^a-z]+', '-', case)}-{tag}-{'api' if api else 'plain'}"
                    site, env, options = self.lay(case, base)
                    log = base / "server.txt"
                    with open(log, "w") as out:
                        server = subprocess.Popen([binary, "serve", ".", "--port", str(self.port), *options, *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
                    found = {}
                    try:
                        deadline = time.time() + 40
                        while "http://" not in log.read_text() and server.poll() is None and time.time() < deadline:
                            time.sleep(0.05)
                        if server.poll() is None:
                            found["get"] = self.call("/?x=1")
                            if api:
                                found["run"] = self.call("/.rusterpret/api/run", {"page": "/", "arguments": {"x": 1}})
                                found["describe"] = self.call("/.rusterpret/api/describe", {"page": "/"})
                                found["mcp"] = self.call("/.rusterpret/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "run", "arguments": {"page": "/", "arguments": {"x": 1}}}})
                                found["second"] = self.call("/?x=2")
                    finally:
                        try:
                            os.killpg(server.pid, signal.SIGTERM)
                        except ProcessLookupError:
                            pass
                        server.wait(30)
                        subprocess.run(["chmod", "-R", "u+w", str(base)])
                    blob = json.dumps(found).replace(str(site), "<served>")
                    paths = sorted(set(re.findall(r"/srv/az5-runner[^\s\"'\\`:,)\]]*", blob)))
                    status = found.get("get", (None, {}, "the server did not start"))[0]
                    body = found.get("get", (0, {}, log.read_text()[-300:]))[2]
                    journal = [l for l in log.read_text().splitlines() if l.startswith("rusterpret:")]
                    print(f"{case} | {tag} {'api' if api else 'plain'}: {status}; paths in the answers: {[p.replace(str(base), 'B').replace(home, 'HOME') for p in paths] or 'none'}")
                    print(f"    body: {body[:330]!r}".replace(str(base), "B").replace(home, "HOME"))
                    if api:
                        print(f"    output of the server: {[j[:150].replace(str(base), 'B') for j in journal[:2]]}")


Cold(sys.argv[1], int(sys.argv[2])).run(sys.argv[3].split(","), [pair.split("=", 1) for pair in sys.argv[4:]])
