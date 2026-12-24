import json, os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path


class Pwd:
    def __init__(self, root, work, port, binaries):
        self.root, self.work, self.port, self.binaries = Path(root), Path(work).resolve(), port, binaries

    def lay(self, base, env_config=None):
        site = base / "real/site"
        texts = {"Cargo.toml": '[package]\nname = "pw"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
                 "index.rs": 'pub fn run() -> String {\n    option_env!("PWD").unwrap_or("-").to_string()\n}\n', "src/main.rs": "fn main() {\n    println!(\"{}\", pw::run());\n}\n",
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() {}\n"}
        if env_config:
            texts[".cargo/config.toml"] = env_config
        for name, text in texts.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir()
        (base / "other").mkdir()
        os.symlink(site, base / "lnk")
        os.symlink(base / "lnk", base / "chain")
        (base / "a").mkdir()
        os.symlink(base / "real/site/b", base / "a/tob")
        return site

    def env(self, base, pwd, api):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_TOKEN="t")
        if pwd is None:
            env.pop("PWD", None)
        else:
            env["PWD"] = pwd
        return env

    def native(self, base, logical):
        env = self.env(base, logical, False)
        env["CARGO_TARGET_DIR"] = str(base / "native")
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=logical, env=env, capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else "fails " + done.stderr[-100:]

    def served(self, base, cwd, argument, pwd, binary, tag, api):
        env = self.env(base, pwd, api)
        env["RUSTERPRET_CACHE"] = str(base / f"cache-{tag}")
        log = base / f"server-{tag}-{api}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", argument, "--port", str(self.port), *(["--api"] if api else [])], cwd=cwd, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            deadline = time.time() + 300
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline:
                    return "no start: " + log.read_text()[-200:]
                time.sleep(0.05)
            if api:
                request = urllib.request.Request(f"http://127.0.0.1:{self.port}/.rusterpret/api/run", data=json.dumps({"page": "/"}).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
                with urllib.request.urlopen(request, timeout=300) as reply:
                    body = json.loads(reply.read().decode())
                    return f"{body['status']} {' '.join(body['body'].split())[:160]}"
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=300) as reply:
                    return reply.read().decode().strip()
            except urllib.error.HTTPError as error:
                return f"{error.code} {' '.join(error.read().decode().split())[:160]}"
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)

    def run(self):
        slot = 0
        for label, make in self.cases():
            slot += 1
            base = self.work / f"p{slot}"
            env_config, cwd, argument, pwd, logical = make(base)
            self.lay(base, env_config)
            native = self.native(base, logical) if logical else "(no shell reaches it so)"
            print(f"{label}\n   cargo run in {str(logical).replace(str(base), 'B') if logical else '-'}: {native}".replace(str(base), "B"), flush=True)
            for tag, binary in self.binaries:
                got = self.served(base, cwd(base) if callable(cwd) else cwd, argument, pwd(base) if callable(pwd) else pwd, binary, tag, False)
                print(f"   {tag:4} plain: {got}".replace(str(base), "B"), flush=True)
            if label.startswith("[api]"):
                got = self.served(base, cwd(base) if callable(cwd) else cwd, argument, pwd(base) if callable(pwd) else pwd, self.binaries[-1][1], "api", True)
                print(f"   {self.binaries[-1][0]:4} --api: {got}".replace(str(base), "B"), flush=True)

    def cases(self):
        S = lambda b: str(b / "real/site")
        return [
            ("in the link, PWD the link", lambda b: (None, b / "lnk", ".", str(b / "lnk"), b / "lnk")),
            ("[api] in the link, PWD the link", lambda b: (None, b / "lnk", ".", str(b / "lnk"), b / "lnk")),
            ("through a chain of links", lambda b: (None, b / "chain", ".", str(b / "chain"), b / "chain")),
            ("from the parent, argument lnk, PWD the parent", lambda b: (None, b, "lnk", str(b), b / "lnk")),
            ("from the parent, argument ./lnk/../lnk", lambda b: (None, b, "./lnk/../lnk", str(b), b / "lnk")),
            ("from other, argument ../lnk", lambda b: (None, b / "other", "../lnk", str(b / "other"), b / "lnk")),
            ("argument with doubled slashes", lambda b: (None, b, str(b) + "//lnk//", str(b), b / "lnk")),
            ("argument a/tob/.. (lexically a, physically the site)", lambda b: (None, b, "a/tob/..", str(b), None)),
            ("argument lnk/b/.. (lexically lnk, physically the site)", lambda b: (None, b, "lnk/b/..", str(b), b / "lnk")),
            ("PWD names another folder than the working folder", lambda b: (None, b / "lnk", ".", str(b / "other"), None)),
            ("PWD relative", lambda b: (None, b / "lnk", ".", "lnk", None)),
            ("no PWD at all", lambda b: (None, b / "lnk", ".", None, None)),
            ("PWD with .. naming the site", lambda b: (None, b / "lnk", ".", str(b / "other/../lnk"), None)),
            ("[env] PWD forced, through the link", lambda b: ('[env]\nPWD = { value = "/forced", force = true }\n', b / "lnk", ".", str(b / "lnk"), b / "lnk")),
            ("[env] PWD not forced, through the link", lambda b: ('[env]\nPWD = "/plain"\n', b / "lnk", ".", str(b / "lnk"), b / "lnk")),
            ("[env] PWD forced to the folder of the site", lambda b: ('[env]\nPWD = { value = ".", relative = true, force = true }\n', b / "lnk", ".", str(b / "lnk"), b / "lnk")),
        ]


if __name__ == "__main__":
    Pwd(sys.argv[1], sys.argv[2], int(sys.argv[3]), [tuple(a.split("=", 1)) for a in sys.argv[4:]]).run()
