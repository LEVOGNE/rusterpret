import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path


class Small:
    def __init__(self, root, work, port, binary):
        self.root, self.work, self.port, self.binary = Path(root), Path(work).resolve(), port, binary

    def lay(self, base, libraries, calls, profile, edges):
        site = base / "site"
        deps = "".join(f'{name} = {{ path = "{name}" }}\n' for name in libraries)
        arms = "".join(f"        {n} => ({call}) as i64,\n" for n, call in enumerate(calls))
        files = {
            "Cargo.toml": '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\n' + deps + profile,
            "index.rs": "use std::hint::black_box;\n\npub fn run(n: i32) -> String {\n    let value: i64 = match n {\n" + arms + "        _ => 0,\n    };\n    let _ = black_box(0);\n    value.to_string()\n}\n",
            "src/main.rs": "fn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n    for n in 0..%d {\n        match std::panic::catch_unwind(|| page::run(n)) {\n            Ok(value) => println!(\"{value}\"),\n            Err(_) => println!(\"panic\"),\n        }\n    }\n}\n" % len(calls),
            "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
        }
        for name, text in libraries.items():
            below = "".join(f'{other} = {{ path = "../{other}" }}\n' for other in edges.get(name, []))
            files[f"{name}/Cargo.toml"] = f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n{below}'
            files[f"{name}/src/lib.rs"] = text
        for name, text in files.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir(exist_ok=True)
        return site

    def environment(self, base):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"))
        return env

    def native(self, base, site):
        env = self.environment(base)
        env["CARGO_TARGET_DIR"] = str(base / "native")
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
        return done.stdout.split() if done.returncode == 0 else ["cargo fails: " + done.stderr.strip()[-300:]]

    def start(self, base, site):
        log = base / f"server-{time.time_ns()}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=self.environment(base), start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None:
                raise SystemExit(log.read_text())
            time.sleep(0.05)
        return server

    def ask(self, count):
        got = []
        for n in range(count):
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?n={n}", timeout=300) as reply:
                    got.append(reply.read().decode().strip())
            except urllib.error.HTTPError as error:
                body = " ".join(error.read().decode().split())
                got.append("panic" if error.code == 500 and "panicked" in body else f"{error.code}:{body[60:200]}")
        return got

    @staticmethod
    def stop(server):
        try:
            os.killpg(server.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        server.wait(30)

    def compare(self, label, base, libraries, calls, profile, edges):
        site = self.lay(base, libraries, calls, profile, edges)
        native = self.native(base, site)
        server = self.start(base, site)
        served = self.ask(len(calls))
        self.stop(server)
        marks = ["ok" if a == b else ("501" if b.startswith("501") else "WRONG") for a, b in zip(native, served)]
        print(f"{label}\n   cargo run: {' '.join(native)}\n   served:    {' | '.join(s[:60] for s in served)}\n   {' '.join(marks)}", flush=True)
        return site, native, served


M = '''use std::hint::black_box;

pub fn mk<T: Into<u8> + Copy + 'static>(t: T) -> Box<dyn Fn(u8) -> u8> {
    Box::new(move |x| x + t.into())
}

pub fn fp<T: Into<u8> + Default>() -> fn(u8) -> u8 {
    |x| x + black_box(200) + T::default().into()
}

pub fn direct<T: Into<u8> + Copy>(t: T, y: u8) -> u8 {
    (move |x: u8| x + t.into())(y)
}

pub trait Shown {
    fn shown(&self) -> u8;
}

pub struct Wrapped<T>(pub T);

impl<T: Into<u8> + Copy> Shown for Wrapped<T> {
    fn shown(&self) -> u8 {
        self.0.into() + black_box(200)
    }
}

pub fn dynamic<T: Into<u8> + Copy + 'static>(t: T) -> Box<dyn Shown> {
    Box::new(Wrapped(t))
}

pub fn quiet<T: Copy>(t: T) -> (T, T) {
    (t, t)
}
'''
USER = '''use std::hint::black_box;

pub fn use_it() -> u8 {
    let _ = m::quiet(black_box(1u8));
    m::mk(1u8)(black_box(2)) + m::fp::<u8>()(1).wrapping_sub(200) + m::direct(1u8, 2) + m::dynamic(1u8).shown().wrapping_sub(200)
}
'''
CALLS = ["m::mk(100u8)(black_box(200))", "m::fp::<u8>()(black_box(100))", "m::direct(100u8, black_box(200))", "m::dynamic(100u8).shown()", "m::quiet(black_box(7u8)).0", "a::use_it()", "b::use_it()"]

INNER = '''use std::hint::black_box;

pub fn inner() -> u8 {
    <u8 as std::iter::Sum>::sum(black_box([200u8, 100]).iter().copied())
}
'''

if __name__ == "__main__":
    s = Small(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
    off = lambda *names: "".join(f"\n[profile.dev.package.{name}]\noverflow-checks = false\n" for name in names)
    libraries, edges = {"m": M, "a": USER, "b": USER}, {"a": ["m"], "b": ["m"]}
    for slot, (label, profile) in enumerate((("uniform", ""), ("a off", off("a")), ("b off", off("b")), ("a and b off", off("a", "b")), ("m off", off("m")), ("page off, a on", "\n[profile.dev]\noverflow-checks = false\n\n[profile.dev.package.a]\noverflow-checks = true\n"), ("page off, b on", "\n[profile.dev]\noverflow-checks = false\n\n[profile.dev.package.b]\noverflow-checks = true\n"))):
        s.compare(f"shared instance with a closure behind dyn or a function pointer: {label}", s.work / f"m{slot}", libraries, CALLS, profile, edges)
    calls = ["black_box([200u8, 100]).iter().copied().sum::<u8>()", "m::inner()", "l::id(1)"]
    libraries = {"m": INNER, "l": "pub fn id(x: u8) -> u8 {\n    x\n}\n"}
    first, second = off("m"), off("l")
    base = s.work / "stale"
    site, native_first, served_first = s.compare("state one: m off", base, libraries, calls, first, {})
    server = s.start(base, site)
    one = s.ask(len(calls))
    manifest = (site / "Cargo.toml").read_text()
    (site / "Cargo.toml").write_text(manifest.replace(first, second))
    two = s.ask(len(calls))
    (site / "Cargo.toml").write_text(manifest)
    three = s.ask(len(calls))
    s.stop(server)
    fresh = s.work / "stale-fresh"
    _, native_second, served_second = s.compare("state two, fresh: l off, m on", fresh, libraries, calls, second, {})
    print(f"running server: state one {one}, changed to state two {two} (cargo run {native_second}: {'ok' if two == native_second else 'WRONG, stale'}), back {three} ({'ok' if three == native_first else 'WRONG, stale'})")
