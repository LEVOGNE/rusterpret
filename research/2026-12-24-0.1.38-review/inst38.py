import json, os, shutil, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path

M = '''use std::hint::black_box;
use std::ops::Add;

pub fn plain(a: u8, b: u8) -> u8 {
    a + b
}

#[inline]
pub fn inlined(a: u8, b: u8) -> u8 {
    a + b
}

#[inline(never)]
pub fn never<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

pub fn generic<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

pub fn sum_generic<I: Iterator<Item = u8>>(i: I) -> u8 {
    i.sum()
}

pub fn shared() -> u8 {
    black_box([200u8, 100]).iter().copied().sum()
}

pub fn uses_generic() -> u8 {
    generic(black_box(200u8), black_box(100u8))
}

pub const fn constant(a: u8) -> u8 {
    a + 200
}

pub const FOLDED: u8 = constant(5);

pub trait Tr {
    fn val(&self) -> u8;
    fn dflt(&self) -> u8 {
        self.val() + black_box(200)
    }
}

pub struct Own(pub u8);

impl Tr for Own {
    fn val(&self) -> u8 {
        self.0
    }
}

pub fn boxed() -> Box<dyn Tr> {
    Box::new(Own(100))
}

pub fn through(value: &dyn Tr) -> u8 {
    value.dflt()
}

pub fn through_generic<T: Tr>(value: &T) -> u8 {
    value.dflt()
}

pub fn closure() -> impl Fn(u8) -> u8 {
    |x| x + black_box(200)
}

pub fn boxed_closure() -> Box<dyn Fn(u8) -> u8> {
    Box::new(|x| x + black_box(200))
}

pub fn apply<F: Fn(u8) -> u8>(f: F, x: u8) -> u8 {
    f(x)
}

pub fn pow_inside(a: u8) -> u8 {
    a.pow(3)
}

pub fn next_power(a: u8) -> u8 {
    a.next_power_of_two()
}

pub fn abs_inside(a: i8) -> i8 {
    a.abs()
}

pub fn product(v: &[u8]) -> u8 {
    v.iter().product()
}

pub fn checked(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

pub fn wrapping(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

pub struct Holder<T: Copy + Into<u32>>(pub T);

impl<T: Copy + Into<u32>> Holder<T> {
    pub fn tripled(&self) -> u8 {
        let x = self.0.into() as u8;
        x * black_box(3)
    }
}

pub fn pointer() -> fn(u8, u8) -> u8 {
    plain
}

pub fn generic_pointer() -> fn(u8, u8) -> u8 {
    generic::<u8>
}
'''

L = '''use std::hint::black_box;

pub fn via_plain(a: u8, b: u8) -> u8 {
    m::plain(a, b)
}

pub fn via_inlined(a: u8, b: u8) -> u8 {
    m::inlined(a, b)
}

pub fn via_generic(a: u8, b: u8) -> u8 {
    m::generic(a, b)
}

pub fn via_never(a: u8, b: u8) -> u8 {
    m::never(a, b)
}

pub fn own_add(a: u8, b: u8) -> u8 {
    a + b
}

pub fn sum_inside(v: &[u8]) -> u8 {
    v.iter().sum()
}

pub fn shared() -> u8 {
    black_box([200u8, 100]).iter().copied().sum()
}

pub struct Mine(pub u8);

impl m::Tr for Mine {
    fn val(&self) -> u8 {
        self.0
    }
}

pub fn mine_default() -> u8 {
    use m::Tr;
    Mine(100).dflt()
}

pub fn mine_through() -> u8 {
    m::through(&Mine(100))
}

pub fn closure_into_m(x: u8) -> u8 {
    m::apply(|y| y + black_box(200), x)
}

pub fn closure_of_m(x: u8) -> u8 {
    m::closure()(x)
}

pub fn holder(x: u8) -> u8 {
    m::Holder(x).tripled()
}

pub fn constant(x: u8) -> u8 {
    m::constant(x)
}

pub fn generic_in_l<T: Into<u32>>(a: T) -> u8 {
    m::generic(a.into() as u8, black_box(200))
}
'''

REG = '''
pub fn reg_plain(a: u8, b: u8) -> u8 {
    a + b
}

pub fn reg_generic<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

pub fn reg_sum(v: &[u8]) -> u8 {
    v.iter().sum()
}

pub fn reg_apply<F: Fn(u8) -> u8>(f: F, x: u8) -> u8 {
    f(x)
}
'''

CALLS = [
    "(a + b) as i64",
    "[a, b].iter().sum::<u8>() as i64",
    "[a, b].iter().copied().sum::<u8>() as i64",
    "b.pow(3) as i64",
    "m::plain(a, b) as i64",
    "m::inlined(a, b) as i64",
    "m::never(a, b) as i64",
    "m::generic(a, b) as i64",
    "m::generic(a as u16, 65500u16) as i64",
    "m::sum_generic([a, b].into_iter()) as i64",
    "m::shared() as i64",
    "m::uses_generic() as i64",
    "m::constant(b) as i64",
    "m::FOLDED as i64",
    "m::boxed().dflt() as i64",
    "m::through(&Page(b)) as i64",
    "m::through_generic(&Page(b)) as i64",
    "Page(b).dflt() as i64",
    "m::Own(b).dflt() as i64",
    "m::through(&m::Own(b)) as i64",
    "m::closure()(b) as i64",
    "m::boxed_closure()(b) as i64",
    "m::apply(|x| x + black_box(200), b) as i64",
    "m::apply(m::closure(), b) as i64",
    "m::pow_inside(b) as i64",
    "m::next_power(a) as i64",
    "a.next_power_of_two() as i64",
    "m::abs_inside(black_box(-128)) as i64",
    "black_box(-128i8).abs() as i64",
    "m::product(&[a, b]) as i64",
    "[a, b].iter().product::<u8>() as i64",
    "m::checked(a, b).map_or(-1, |v| v as i64)",
    "m::wrapping(a, b) as i64",
    "m::Holder(b).tripled() as i64",
    "m::Holder(black_box(100u16)).tripled() as i64",
    "m::pointer()(a, b) as i64",
    "m::generic_pointer()(a, b) as i64",
    "l::via_plain(a, b) as i64",
    "l::via_inlined(a, b) as i64",
    "l::via_generic(a, b) as i64",
    "l::via_never(a, b) as i64",
    "l::own_add(a, b) as i64",
    "l::sum_inside(&[a, b]) as i64",
    "l::shared() as i64",
    "l::mine_default() as i64",
    "l::mine_through() as i64",
    "l::Mine(b).dflt() as i64",
    "l::closure_into_m(b) as i64",
    "l::closure_of_m(b) as i64",
    "l::holder(b) as i64",
    "l::constant(b) as i64",
    "l::generic_in_l(b) as i64",
    "l::generic_in_l(black_box(100u16)) as i64",
    "rusterpret_test_faulty::reg_plain(a, b) as i64",
    "rusterpret_test_faulty::reg_generic(a, b) as i64",
    "rusterpret_test_faulty::reg_sum(&[a, b]) as i64",
    "rusterpret_test_faulty::reg_apply(|x| x + black_box(200), b) as i64",
    "rusterpret_test_faulty::reg_apply(m::closure(), b) as i64",
    "(black_box(-128i8)).wrapping_neg() as i64",
    "(-black_box(-128i8)) as i64",
    "(black_box(1u8) << black_box(9u32)) as i64",
    "{ let f: fn(u8, u8) -> u8 = m::plain; f(a, b) as i64 }",
    "{ let f: fn(u8, u8) -> u8 = m::generic::<u8>; f(a, b) as i64 }",
    "[a, b].iter().map(|x| *x).fold(0u8, |s, x| s + x) as i64",
    "std::iter::once(a).chain(std::iter::once(b)).sum::<u8>() as i64",
]


class Inst:
    HEAD = '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nl = { path = "l" }\nm = { path = "m" }\nrusterpret-test-faulty = "=0.1.0"\n'

    def __init__(self, root, work, port, binary):
        self.root, self.work, self.port, self.binary = Path(root), Path(work).resolve(), port, binary

    @staticmethod
    def profile(dev=None, **packages):
        text = ""
        if dev:
            text += "\n[profile.dev]\n" + "".join(f"{k} = {v}\n" for k, v in dev.items())
        for name, settings in packages.items():
            key = {"star": '"*"', "reg": "rusterpret-test-faulty"}.get(name, name)
            text += f"\n[profile.dev.package.{key}]\n" + "".join(f"{k} = {v}\n" for k, v in settings.items())
        return text

    def cases(self):
        on, off = {"overflow-checks": "true"}, {"overflow-checks": "false"}
        o = lambda level, extra=None: dict({"opt-level": level}, **(extra or {}))
        ck = lambda v: {"overflow-checks": v}
        P = self.profile
        return {
            "uniform": P(),
            "l off": P(l=off),
            "m off": P(m=off),
            "registry crate off": P(reg=off),
            "l and m off": P(l=off, m=off),
            "page off, all others on": P(dev=off, star=on),
            "page off, l on": P(dev=off, l=on),
            "page off, m on": P(dev=off, m=on),
            "page off, registry crate on": P(dev=off, reg=on),
            "opt 1, m off": P(dev=o(1), m=off),
            "opt 1, l off": P(dev=o(1), l=off),
            "opt 2, m off": P(dev=o(2), m=off),
            "opt 3, m off": P(dev=o(3), m=off),
            "opt 3, l off": P(dev=o(3), l=off),
            'opt "s", m off': P(dev=o('"s"'), m=off),
            "page opt 0, m opt 3 and off": P(m=o(3, off)),
            "page opt 3, m opt 0 and off": P(dev=o(3), m=o(0, off)),
            "page opt 3 and off, m opt 0 and on, l opt 1 and on": P(dev=o(3, off), m=o(0, on), l=o(1, on)),
            "page opt 0, l opt 3 and off, m opt 0": P(l=o(3, off)),
            "uniform but opt levels differ": P(m=o(3), l=o(1)),
            "all off uniform": P(dev=off),
        }

    def page(self):
        arms = "".join(f"        {n} => {call},\n" for n, call in enumerate(CALLS))
        return ("use m::Tr;\nuse std::hint::black_box;\n\npub struct Page(pub u8);\n\nimpl m::Tr for Page {\n    fn val(&self) -> u8 {\n        self.0\n    }\n}\n\n"
                "pub fn run(n: i32) -> String {\n    let (a, b) = (black_box(200u8), black_box(100u8));\n    let value: i64 = match n {\n" + arms + "        _ => 0,\n    };\n    value.to_string()\n}\n")

    def lay(self, base, profile):
        site, home = base / "site", base / "home"
        main = "fn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n    for n in 0..%d {\n        match std::panic::catch_unwind(|| page::run(n)) {\n            Ok(value) => println!(\"{value}\"),\n            Err(_) => println!(\"panic\"),\n        }\n    }\n}\n" % len(CALLS)
        files = {"Cargo.toml": self.HEAD + profile, "index.rs": self.page(), "src/main.rs": main,
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "l/Cargo.toml": '[package]\nname = "l"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nm = { path = "../m" }\n', "l/src/lib.rs": L,
                 "m/Cargo.toml": '[package]\nname = "m"\nversion = "0.1.0"\nedition = "2024"\n', "m/src/lib.rs": M}
        for name, text in files.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        vendor = home / "vendor/rusterpret-test-faulty-0.1.0"
        shutil.copytree(self.root / "tests/crates/rusterpret-test-faulty-0.1.0", vendor)
        sums = vendor / ".cargo-checksum.json"
        if sums.exists():
            sums.write_text(json.dumps({"files": {}, "package": json.loads(sums.read_text())["package"]}))
        source = vendor / "src/lib.rs"
        source.write_text(source.read_text() + REG)
        (home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{home / "vendor"}"\n')
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=site, env=self.environment(base), capture_output=True)
        return site

    def environment(self, base):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="t")
        return env

    def native(self, base, site):
        env = self.environment(base)
        env["CARGO_TARGET_DIR"] = str(base / "native")
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
        if done.returncode:
            return ["cargo fails: " + done.stderr.strip()[-300:]]
        return done.stdout.split()

    def served(self, base, site, api=False):
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=self.environment(base), start_new_session=True)
        got = []
        try:
            deadline = time.time() + 300
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline:
                    return ["no start: " + log.read_text()[-200:]]
                time.sleep(0.05)
            for n in range(len(CALLS)):
                try:
                    with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?n={n}", timeout=300) as reply:
                        got.append(reply.read().decode().strip())
                except urllib.error.HTTPError as error:
                    body = " ".join(error.read().decode().split())
                    got.append("panic" if error.code == 500 and "panicked" in body else f"{error.code}: {body[:240]}")
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)
        return got

    def run(self, only):
        total = wrong = 0
        for slot, (name, profile) in enumerate(self.cases().items()):
            if only and not any(o == name for o in only):
                continue
            base = self.work / f"c{slot}"
            site = self.lay(base, profile)
            native, served = self.native(base, site), self.served(base, site)
            if len(native) != len(CALLS):
                print(f"{name}: native {native}", flush=True)
                continue
            refused = all(a.startswith("501") for a in served)
            if refused:
                print(f"{name}: REFUSED {served[0][:330]}\n   cargo run: {' '.join(native)}", flush=True)
                continue
            differing = [(n, native[n], served[n]) for n in range(len(CALLS)) if n >= len(served) or native[n] != served[n]]
            total += len(CALLS)
            wrong += len(differing)
            print(f"{name}: {len(CALLS) - len(differing)} of {len(CALLS)} as cargo run", flush=True)
            for n, want, got in differing:
                print(f"   DIFFERENT call {n} `{CALLS[n]}`: cargo run {want}, served {got[:200]}", flush=True)
        print(f"total {total - wrong} of {total}")


if __name__ == "__main__":
    Inst(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run(sys.argv[5:])
