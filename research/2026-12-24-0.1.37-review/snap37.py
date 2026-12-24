import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path

NAMES = ["A", "B", "C", "D", "E.F", "G", "H", "I", "J", "K"]


class Snap:
    def __init__(self, root, work, port, binaries):
        self.root, self.work, self.port, self.binaries = Path(root), Path(work).resolve(), port, binaries

    def page(self):
        items = "".join(f'        option_env!("{n}").unwrap_or("-").to_string(),\n' for n in NAMES)
        return ("pub fn run() -> String {\n    let flags = format!(\"{}{}{}\", cfg!(one), cfg!(two), cfg!(three));\n    [\n" + items +
                "        flags,\n    ]\n    .join(\"|\")\n}\n")

    def cases(self):
        return {
            "relative value from the project, relative = true from the home": ({"project": '[env]\nA.value = "p"\n', "home": '[env]\nA = { value = "h", relative = true }\n'}, {}),
            "relative = true from the project, value from the home only": ({"project": '[env]\nA.relative = true\n', "home": '[env]\nA = { value = "h", relative = false }\n'}, {}),
            "relative in the project above": ({"above": '[env]\nA = { value = "sub/x", relative = true }\n'}, {}),
            "relative in the home": ({"home": '[env]\nA = { value = "sub", relative = true }\n'}, {}),
            "strings": ({"project": '[env]\nB = "a # b, c ] ["\nC = \'lit\\\\x # y\'\nD = """two\nlines"""\n"E.F" = "dotted"\nG = "tab\\there"\nH = "\\u00e4\\U0001F600"\nI = " lead and trail "\nJ = ""\nK = "x = y"\n'}, {}),
            "strings without the multi-line one": ({"project": '[env]\nB = "a # b, c ] ["\nC = \'lit\\\\x # y\'\n"E.F" = "dotted"\nG = "tab\\there"\nH = "\\u00e4\\U0001F600"\nI = " lead and trail "\nJ = ""\nK = "x = y"\n'}, {}),
            "a newline written as an escape": ({"project": '[env]\nD = "two\\nlines"\n'}, {}),
            "relative in the project with a dotted name": ({"project": '[env]\n"E.F" = { value = "rel", relative = true }\nA = { value = "rel2", relative = true, force = true }\n'}, {}),
            "force over the server": ({"project": '[env]\nB = { value = "conf", force = true }\nC = "conf"\n'}, {"B": "server", "C": "server"}),
            "list in the home: cap-lints": ({"home": '[build]\nrustflags = ["--cap-lints", "warn", "--cfg", "one"]\n'}, {}),
            "list in the home and the project": ({"home": '[build]\nrustflags = ["--cfg", "one"]\n', "project": '[build]\nrustflags = ["--cfg", "two"]\n'}, {}),
            "target list in the home: cap-lints": ({"home": '[target.x86_64-unknown-linux-gnu]\nrustflags = ["--cap-lints", "warn"]\n'}, {}),
            "rustflags as one string in the home": ({"home": '[build]\nrustflags = "--cap-lints warn --cfg three"\n'}, {}),
            "quoted table key": ({"project": '[env]\n"A" = "quoted"\n\'B\' = "literal-key"\n'}, {}),
            "env in the server for a scalar key": ({"project": '[build]\njobs = 2\n[env]\nA = "x"\n'}, {"CARGO_BUILD_JOBS": "1"}),
        }

    def lay(self, base, files):
        site = base / "up/site"
        texts = {"Cargo.toml": '[package]\nname = "snap"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
                 "index.rs": self.page(), "src/main.rs": "fn main() {\n    println!(\"{}\", snap::run());\n}\n",
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() {}\n"}
        for name, text in texts.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        home = base / "home"
        home.mkdir()
        places = {"project": site / ".cargo/config.toml", "home": home / "config.toml", "above": base / "up/.cargo/config.toml"}
        for where, text in files.items():
            places[where].parent.mkdir(parents=True, exist_ok=True)
            places[where].write_text(text)
        return site, home

    def environment(self, home, extra, cache):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(home), RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN="t")
        env.update(extra)
        return env

    def native(self, base, site, home, extra):
        env = self.environment(home, extra, base / "cache")
        env["CARGO_TARGET_DIR"] = str(base / "native")
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else "cargo fails: " + done.stderr.strip()[-160:]

    def served(self, base, site, home, extra, binary, tag):
        log = base / f"server-{tag}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(self.port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=self.environment(home, extra, base / f"cache-{tag}"), start_new_session=True)
        try:
            deadline = time.time() + 300
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline:
                    return "no start: " + log.read_text()[-200:]
                time.sleep(0.05)
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=300) as reply:
                    return reply.read().decode().strip()
            except urllib.error.HTTPError as error:
                return f"{error.code}: " + " ".join(error.read().decode().split())[:300]
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)

    def run(self, only):
        for slot, (name, (files, extra)) in enumerate(self.cases().items()):
            if only and not any(o in name for o in only):
                continue
            base = self.work / f"s{slot}"
            site, home = self.lay(base, files)
            native = self.native(base, site, home, extra)
            print(name, flush=True)
            print(f"   cargo run: {native}".replace(str(base), "B"), flush=True)
            for tag, binary in self.binaries:
                got = self.served(base, site, home, extra, binary, tag)
                mark = "SAME" if got == native else "DIFF"
                print(f"   {tag:9} {mark}: {got}".replace(str(base), "B"), flush=True)


if __name__ == "__main__":
    Snap(sys.argv[1], sys.argv[2], int(sys.argv[3]), [tuple(a.split("=", 1)) for a in sys.argv[4:] if "=" in a]).run([a for a in sys.argv[4:] if "=" not in a])
