import json, os, re, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from any30 import Any

PAGE = 'pub fn run(x: i32) -> String {\n    let total: i32 = (0..x).map(|_| i32::MAX).sum();\n    format!("{} {} {} {} {} {}", cfg!(one), cfg!(two), cfg!(three), cfg!(four), total, mylib::next(x))\n}\n'
LIB = "pub fn next(start: i32) -> i32 {\n    start + 1\n}\n"


class Cases:
    def __init__(self, root, work, port, binary, tag):
        self.root, self.work, self.port, self.binary, self.tag = Path(root), Path(work).resolve(), port, binary, tag

    def cases(self):
        cfg = lambda text: (lambda p: self.put(p, ".cargo/config.toml", text))
        man = lambda text: (lambda p: self.put(p, "Cargo.toml", text, "a"))
        w = lambda p, name: str(p.work / name)
        return {
            "no setting": (lambda p: None, {}, True),
            "build.rustflags": (cfg('[build]\nrustflags = ["--cfg", "one"]\n'), {}, True),
            "build.rustflags as one string": (cfg('[build]\nrustflags = "--cfg one --cfg two"\n'), {}, True),
            "target.<triple> beside build": (cfg('[build]\nrustflags = ["--cfg", "one"]\n\n[target.x86_64-unknown-linux-gnu]\nrustflags = ["--cfg", "two"]\n'), {}, True),
            "cfg(unix) beside build": (cfg('[build]\nrustflags = ["--cfg", "one"]\n\n[target.\'cfg(unix)\']\nrustflags = ["--cfg", "three"]\n'), {}, True),
            "cfg(not(unix)) beside build": (cfg('[build]\nrustflags = ["--cfg", "one"]\n\n[target.\'cfg(not(unix))\']\nrustflags = ["--cfg", "four"]\n'), {}, True),
            "all and any with values": (cfg('[target.\'cfg(all(unix, target_pointer_width = "64"))\']\nrustflags = ["--cfg", "three"]\n\n[target.\'cfg(any(windows, target_os = "linux"))\']\nrustflags = ["--cfg", "four"]\n'), {}, True),
            "triple and cfg together": (cfg('[target.x86_64-unknown-linux-gnu]\nrustflags = ["--cfg", "two"]\n\n[target.\'cfg(target_feature = "sse2")\']\nrustflags = ["--cfg", "three"]\n'), {}, True),
            "cfg that depends on a flag": (cfg('[build]\nrustflags = ["--cfg", "one"]\n\n[target.\'cfg(one)\']\nrustflags = ["--cfg", "two"]\n'), {}, True),
            "cfg(true) and cfg(false)": (cfg('[target.\'cfg(true)\']\nrustflags = ["--cfg", "three"]\n\n[target.\'cfg(false)\']\nrustflags = ["--cfg", "four"]\n'), {}, True),
            "odd spacing and nesting": (cfg('[target.\'cfg( all( not( windows ) , any( unix , target_os="none" ) ) )\']\nrustflags = ["--cfg", "four"]\n'), {}, True),
            "cfg with a name of a key and value form": (cfg('[target.\'cfg(target_os)\']\nrustflags = ["--cfg", "one"]\n\n[target.\'cfg(unix = "x")\']\nrustflags = ["--cfg", "two"]\n\n[target.\'cfg(target_family = "unix")\']\nrustflags = ["--cfg", "three"]\n'), {}, True),
            "env RUSTFLAGS": (lambda p: None, {"RUSTFLAGS": "--cfg two"}, True),
            "env CARGO_BUILD_RUSTFLAGS over the configuration": (cfg('[build]\nrustflags = ["--cfg", "one"]\n'), {"CARGO_BUILD_RUSTFLAGS": "--cfg three"}, True),
            "env CARGO_ENCODED_RUSTFLAGS": (lambda p: None, {"CARGO_ENCODED_RUSTFLAGS": "--cfg\x1ffour"}, True),
            "env CARGO_TARGET_<triple>_RUSTFLAGS": (cfg('[build]\nrustflags = ["--cfg", "one"]\n'), {"CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS": "--cfg two"}, True),
            "resolver.lockfile-path": (lambda p: self.put(p, ".cargo/config.toml", f'[resolver]\nlockfile-path = "{w(p, "stray-lock")}/Cargo.lock"\n'), {}, False),
            "build.build-dir": (lambda p: self.put(p, ".cargo/config.toml", f'[build]\nbuild-dir = "{w(p, "stray-build")}"\n'), {}, False),
            "env CARGO_BUILD_BUILD_DIR": (lambda p: None, lambda p: {"CARGO_BUILD_BUILD_DIR": w(p, "stray-build")}, False),
            "env CARGO_RESOLVER_LOCKFILE_PATH": (lambda p: None, lambda p: {"CARGO_RESOLVER_LOCKFILE_PATH": w(p, "stray-lock") + "/Cargo.lock"}, False),
            "unstable.advanced-env with a table by env": (cfg('[unstable]\nadvanced-env = true\n'), {"CARGO_BUILD_RUSTFLAGS": "--cfg one"}, False),
            "profile.dev overflow-checks off": (man('\n[profile.dev]\noverflow-checks = false\n'), {}, True),
            "overflow-checks off for the local library only": (man('\n[profile.dev.package.mylib]\noverflow-checks = false\n'), {}, False),
            "overflow-checks off for the crate only": (man('\n[profile.dev.package.rusterpret-test-faulty]\noverflow-checks = false\n'), {}, False),
            "default-members with a library member": (lambda p: (self.put(p, "Cargo.toml", '\n[workspace]\nmembers = ["extra"]\ndefault-members = [".", "extra"]\n', "a"), self.put(p, "extra/Cargo.toml", '[package]\nname = "extra"\nversion = "0.1.0"\nedition = "2024"\n'), self.put(p, "extra/src/lib.rs", "pub fn e() {}\n")), {}, True),
            "default-members with a binary member": (lambda p: (self.put(p, "Cargo.toml", '\n[workspace]\nmembers = ["extra"]\ndefault-members = [".", "extra"]\n', "a"), self.put(p, "extra/Cargo.toml", '[package]\nname = "extra"\nversion = "0.1.0"\nedition = "2024"\n'), self.put(p, "extra/src/main.rs", "fn main() {}\n")), {}, True),
            "a configuration in the folder of the local library": (lambda p: self.put(p, "mylib/.cargo/config.toml", '[build]\nrustflags = ["--cfg", "one"]\n'), {}, True),
            "include of a file beside": (lambda p: (self.put(p, ".cargo/config.toml", 'include = ["extra.toml"]\n'), self.put(p, ".cargo/extra.toml", '[build]\nrustflags = ["--cfg", "one"]\n')), {}, True),
            "include as a table with path": (lambda p: (self.put(p, ".cargo/config.toml", 'include = [{ path = "extra.toml" }]\n'), self.put(p, ".cargo/extra.toml", '[build]\nrustflags = ["--cfg", "two"]\n')), {}, True),
            "configuration with a hard link": (lambda p: (self.put(p, ".cargo/config.toml", '[build]\nrustflags = ["--cfg", "one"]\n'), os.link(p.site / ".cargo/config.toml", p.site / "alias.toml")), {}, True),
            ".cargo is a link to a folder of the site": (lambda p: (self.put(p, "real/config.toml", '[build]\nrustflags = ["--cfg", "one"]\n'), os.symlink("real", p.site / ".cargo")), {}, True),
            "local library named through a link in the site": (lambda p: (os.symlink("mylib", p.site / "linked"), self.put(p, "Cargo.toml", self.read(p, "Cargo.toml").replace('path = "mylib"', 'path = "linked"'))), {}, True),
            "local library named with ./ and a doubled slash": (lambda p: self.put(p, "Cargo.toml", self.read(p, "Cargo.toml").replace('path = "mylib"', 'path = "./sub/..//mylib/"')) or (p.site / "sub").mkdir(), {}, True),
            "local library by an absolute and a relative path": (lambda p: (self.put(p, "Cargo.toml", f'\n[workspace]\nmembers = ["second"]\n', "a"), self.put(p, "second/Cargo.toml", f'[package]\nname = "second"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nmylib = {{ path = "{p.site}/mylib" }}\n'), self.put(p, "second/src/lib.rs", "pub fn s() -> i32 {\n    mylib::next(1)\n}\n"), self.put(p, "Cargo.toml", self.read(p, "Cargo.toml").replace('[dependencies]\n', '[dependencies]\nsecond = { path = "second" }\n'))), {}, True),
        }

    @staticmethod
    def put(p, name, text, mode="w"):
        path = p.site / name
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, mode) as file:
            file.write(text)

    @staticmethod
    def read(p, name):
        return (p.site / name).read_text()

    def native(self, p, extra):
        env = p.environment()
        env.update(extra)
        env["CARGO_TARGET_DIR"] = str(p.work / "native")
        out = []
        for x in (1, 2):
            done = subprocess.run(["cargo", "run", "--offline", "-q", "--", str(x)], cwd=p.site, env=env, capture_output=True, text=True)
            if done.returncode == 0:
                out.append(done.stdout.strip())
            elif "panicked at" in done.stderr:
                out.append("panic: " + done.stderr.split("panicked at ")[1].splitlines()[1][:60])
            else:
                lines = [l for l in done.stderr.splitlines() if l.startswith("error")]
                out.append("cargo fails: " + (lines[0][:110] if lines else done.stderr.strip()[-110:]))
        return out

    def served(self, p, extra, api):
        env = p.environment()
        env.update(extra)
        env["RUSTERPRET_CACHE"] = str(self.work / "cache")
        log = p.work / f"server-{api}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=p.site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        got = []
        try:
            deadline = time.time() + 300
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline:
                    return ["no start: " + log.read_text()[-200:]], log.read_text()
                time.sleep(0.05)
            for x in (1, 2):
                try:
                    with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x={x}", timeout=300) as reply:
                        got.append(reply.read().decode())
                except urllib.error.HTTPError as error:
                    body = error.read().decode()
                    if "panicked at" in body:
                        got.append("panic: " + body.split("panicked at ")[1].splitlines()[1][:60])
                    else:
                        got.append(f"{error.code}: " + " ".join(body.split())[:330])
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)
        return got, log.read_text()

    def run(self, only):
        for slot, (name, (change, extra, compare)) in enumerate(self.cases().items()):
            if only and name not in only:
                continue
            row = {}
            for mode in ("native", "plain", "api"):
                p = Any(self.root, self.work / f"c{slot}-{self.tag}-{mode}")
                p.lay()
                self.put(p, "index.rs", PAGE)
                self.put(p, "mylib/src/lib.rs", LIB)
                change(p)
                given = extra(p) if callable(extra) else extra
                if mode == "native":
                    row[mode] = self.native(p, given) if compare else ["(not compared)"]
                else:
                    row[mode], log = self.served(p, given, mode == "api")
                stray = [n for n in ("stray-lock", "stray-build") if (p.work / n).exists()]
                if stray:
                    row[mode].append(f"WRITTEN OUTSIDE: {stray}")
                if mode == "api" and any(str(p.work) in a for a in row[mode]):
                    row[mode].append("PATH IN THE ANSWER")
            same = "" if not compare else ("same as cargo run" if row["plain"] == row["native"] else "DIFFERENT FROM cargo run")
            print(f"{name}\n   cargo run: {row['native']}\n   plain:     {[a[:260] for a in row['plain']]} {same}\n   --api:     {[a[:260] for a in row['api']]}".replace(str(self.work), "W"))


if __name__ == "__main__":
    Cases(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4], sys.argv[5]).run(sys.argv[6:])
