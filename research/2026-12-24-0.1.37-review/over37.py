import codecs, os, re, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path


class Over:
    def __init__(self, root, work, port, binary):
        self.root, self.work, self.port, self.binary = Path(root), Path(work).resolve(), port, binary
        source = subprocess.run(["git", "-C", str(root), "show", "92df72f8:tests/acceptance.rs"], capture_output=True, text=True).stdout
        source = source[source.index("impl Instanced {"):]
        take = lambda name: codecs.decode(re.search(rf'const {name}: &\'static str = "(.*?)";\n', source).group(1), "unicode_escape")
        self.library, self.page, self.main = take("LIBRARY"), take("PAGE"), take("MAIN")

    def cases(self):
        head = '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nl = { path = "l" }\n'
        return {
            "control: both on": (head, None, {}),
            "control: package.l off in the manifest": (head + '\n[profile.dev.package.l]\noverflow-checks = false\n', None, {}),
            "package.l off in .cargo/config.toml": (head, '[profile.dev.package.l]\noverflow-checks = false\n', {}),
            "package.\"l@0.1.0\" off in the manifest": (head + '\n[profile.dev.package."l@0.1.0"]\noverflow-checks = false\n', None, {}),
            "package.\"*\" off in the manifest": (head + '\n[profile.dev.package."*"]\noverflow-checks = false\n', None, {}),
            "env CARGO_PROFILE_DEV_PACKAGE_L_OVERFLOW_CHECKS=false": (head, None, {"CARGO_PROFILE_DEV_PACKAGE_L_OVERFLOW_CHECKS": "false"}),
            "env CARGO_PROFILE_DEV_OVERFLOW_CHECKS=false": (head, None, {"CARGO_PROFILE_DEV_OVERFLOW_CHECKS": "false"}),
            "rustflags -C overflow-checks=off in config": (head, '[build]\nrustflags = ["-C", "overflow-checks=off"]\n', {}),
            "rustflags -C debug-assertions=off in config": (head, '[build]\nrustflags = ["-C", "debug-assertions=off"]\n', {}),
            "RUSTFLAGS -Cdebug-assertions=off": (head, None, {"RUSTFLAGS": "-Cdebug-assertions=off"}),
            "package.l debug-assertions off, overflow unset": (head + '\n[profile.dev.package.l]\ndebug-assertions = false\n', None, {}),
            "dev debug-assertions off, overflow unset": (head + '\n[profile.dev]\ndebug-assertions = false\n', None, {}),
            "dev overflow off, package.l debug-assertions on": (head + '\n[profile.dev]\noverflow-checks = false\n\n[profile.dev.package.l]\ndebug-assertions = true\n', None, {}),
            "dev opt-level 3 only": (head + '\n[profile.dev]\nopt-level = 3\n', None, {}),
            "package.l opt-level 3, overflow equal": (head + '\n[profile.dev.package.l]\nopt-level = 3\n', None, {}),
            "dev opt 1, overflow off, package.l opt 0": (head + '\n[profile.dev]\nopt-level = 1\noverflow-checks = false\n\n[profile.dev.package.l]\nopt-level = 0\n', None, {}),
        }

    def lay(self, base, manifest, config):
        site = base / "site"
        files = {"Cargo.toml": manifest, "index.rs": self.page, "src/main.rs": self.main,
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "l/Cargo.toml": '[package]\nname = "l"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n', "l/src/lib.rs": self.library}
        if config:
            files[".cargo/config.toml"] = config
        for name, text in files.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir()
        return site

    def environment(self, base, extra):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"))
        env.update(extra)
        return env

    def native(self, base, site, extra):
        env = self.environment(base, extra)
        env["CARGO_TARGET_DIR"] = str(base / "native")
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
        if done.returncode:
            return ["cargo fails: " + done.stderr.strip()[-150:]]
        return [line.split(" ", 1)[1] for line in done.stdout.splitlines()]

    def served(self, base, site, extra):
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=self.environment(base, extra), start_new_session=True)
        got = []
        try:
            deadline = time.time() + 300
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline:
                    return ["no start: " + log.read_text()[-200:]]
                time.sleep(0.05)
            for n in range(16):
                try:
                    with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?n={n}", timeout=300) as reply:
                        got.append(reply.read().decode().strip())
                except urllib.error.HTTPError as error:
                    body = " ".join(error.read().decode().split())
                    got.append("panic" if error.code == 500 and "panicked" in body else f"{error.code}: {body[:160]}")
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)
        return got

    def run(self, only):
        for slot, (name, (manifest, config, extra)) in enumerate(self.cases().items()):
            if only and not any(o in name for o in only):
                continue
            base = self.work / f"o{slot}"
            site = self.lay(base, manifest, config)
            native, served = self.native(base, site, extra), self.served(base, site, extra)
            refused = all(a.startswith("501") for a in served)
            verdict = "SAME" if native == served else ("REFUSED" if refused else "DIFFERENT")
            print(f"{verdict:9} {name}\n   cargo run: {' '.join(native)}\n   served:    {' | '.join(a[:120] for a in served) if not refused else served[0][:300]}", flush=True)


if __name__ == "__main__":
    Over(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run(sys.argv[5:])
