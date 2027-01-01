import json
import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Project:
    NAMES = ("rusterpret-test-faulty-0.1.0", "rusterpret-test-outer-0.1.0", "rusterpret-test-inner-0.1.0")
    MANIFEST = '[package]\nname = "crated"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nrusterpret-test-faulty = "=0.1.0"\nrusterpret-test-outer = "=0.1.0"\n'
    MAIN = 'fn main() {\n    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    println!("{}", crated::run(x));\n}\n'
    ADDED = (
        '\npub fn described() -> &\'static str {\n    env!("CARGO_PKG_DESCRIPTION")\n}\n'
        'pub fn fixed() -> i32 {\n    VALUE\n}\n'
        'pub fn scaled<T: Into<i64>>(x: T) -> i64 {\n    x.into() * VALUE\n}\n'
        '#[inline]\npub fn inlined() -> i32 {\n    VALUE * 10\n}\n'
        'pub trait Shape {\n    fn area(&self) -> i64;\n    fn twice(&self) -> i64 {\n        self.area() * 2 + VALUE\n    }\n}\n'
        'pub struct Square(pub i64);\n'
        'impl Shape for Square {\n    fn area(&self) -> i64 {\n        self.0 * self.0 * VALUE\n    }\n}\n'
        'impl std::fmt::Display for Square {\n    fn fmt(&self, f: &mut std::fmt::Formatter<\'_>) -> std::fmt::Result {\n        write!(f, "sq{}v{}", self.0, VALUE)\n    }\n}\n'
        'pub fn boxed(side: i64) -> Box<dyn Shape> {\n    Box::new(Square(side + VALUE))\n}\n'
        'pub const LIMIT: i32 = VALUE * 100;\n'
        'pub static NAME: &str = "nameVALUE";\n'
        '#[macro_export]\nmacro_rules! times {\n    ($e:expr) => {\n        $e * VALUE\n    };\n}\n'
    )
    INDEX = 'use rusterpret_test_faulty::Shape;\n\npub fn run(x: i32) -> String {\n    let square = rusterpret_test_faulty::Square(x as i64);\n    format!(\n        "{} {} {} {} {} {} {} {} {} {} {}",\n        rusterpret_test_faulty::described(),\n        rusterpret_test_faulty::fixed(),\n        rusterpret_test_faulty::scaled(x),\n        rusterpret_test_faulty::inlined(),\n        square.twice(),\n        square,\n        rusterpret_test_faulty::boxed(x as i64).area(),\n        rusterpret_test_faulty::LIMIT,\n        rusterpret_test_faulty::NAME,\n        rusterpret_test_faulty::times!(x),\n        rusterpret_test_outer::outer()\n    )\n}\n'
    SHARED = 'pub fn run(x: i32) -> String {\n    format!("{} {}", rusterpret_test_faulty::scaled(x), rusterpret_test_outer::outer())\n}\n'
    FILLER = 'pub fn run(x: i32) -> String {\n    format!("{} {}", rusterpret_test_faulty::fixed() + NUMBER, x)\n}\n'

    def __init__(self, root, work):
        self.root, self.work = Path(root), Path(work).resolve()
        self.site, self.home, self.vendor = self.work / "site", self.work / "home", self.work / "home/vendor"

    def lay(self, fillers):
        files = {"Cargo.toml": self.MANIFEST, "index.rs": self.INDEX, "shared.rs": self.SHARED, "src/main.rs": self.MAIN, "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text()}
        files.update({f"f{n:02}.rs": self.FILLER.replace("NUMBER", str(n)) for n in range(fillers)})
        for name, text in files.items():
            (self.site / name).parent.mkdir(parents=True, exist_ok=True)
            (self.site / name).write_text(text)
        for name in self.NAMES:
            shutil.copytree(self.root / "tests/crates" / name, self.vendor / name)
            sums = self.vendor / name / ".cargo-checksum.json"
            if sums.exists():
                sums.write_text(json.dumps({"files": {}, "package": json.loads(sums.read_text())["package"]}))
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.vendor}"\n')
        self.change(1)
        self.cargo("generate-lockfile", "--offline")

    def change(self, value, touch=True):
        if touch and Project.TOUCH and (self.site / "Cargo.toml").exists():
            with open(self.site / "Cargo.toml", "a") as manifest:
                manifest.write("\n")
        source = self.vendor / self.NAMES[0] / "src/lib.rs"
        source.write_text(source.read_text().split("\npub fn described()")[0] + self.ADDED.replace("VALUE", str(value)))
        inner = self.vendor / self.NAMES[2] / "src/lib.rs"
        text = inner.read_text()
        start = text.index("pub fn level() -> i32 {")
        inner.write_text(text[:start] + f"pub fn level() -> i32 {{\n    {value}\n}}\n" + 'pub const DESCRIBED: &str = env!("CARGO_PKG_DESCRIPTION");\n')
        for name in (self.NAMES[0], self.NAMES[2]):
            manifest = self.vendor / name / "Cargo.toml"
            kept = "".join(line + "\n" for line in manifest.read_text().splitlines() if not line.startswith("description = "))
            manifest.write_text(kept.replace('edition = "2021"\n', f'edition = "2021"\ndescription = "round-{value}"\n', 1))

    def environment(self):
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(CARGO_HOME=str(self.home), RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="t")
        return environment

    def cargo(self, *arguments):
        done = subprocess.run(["cargo", *arguments], cwd=self.site, env=self.environment(), capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(f"cargo {' '.join(arguments)}: {done.stderr[-2000:]}")
        return done.stdout.strip()

    @staticmethod
    def expected(page, value, x):
        if page == "index":
            return f"round-{value} {value} {x * value} {value * 10} {x * x * value * 2 + value} sq{x}v{value} {(x + value) * (x + value) * value} {value * 100} name{value} {x * value} {value + 1000}"
        if page == "shared":
            return f"{x * value} {value + 1000}"
        return f"{value + int(page[1:])} {x}"


class Server:
    def __init__(self, project, binary, port, options):
        self.project, self.port = project, port
        self.log = project.work / f"server-{time.time_ns()}.txt"
        with open(self.log, "w") as output:
            self.process = subprocess.Popen([binary, "serve", ".", "--port", str(port), *options], cwd=project.site, stdout=output, stderr=subprocess.STDOUT, env=project.environment(), start_new_session=True)
        while "\nhttp://" not in self.text() and "\napi http://" not in self.text():
            if self.process.poll() is not None:
                raise SystemExit(self.text())
            time.sleep(0.05)

    def text(self):
        return self.log.read_text(errors="replace")

    def get(self, page, x):
        begun = time.perf_counter()
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{'' if page == 'index' else page}?x={x}", timeout=300) as reply:
                status, body = reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            status, body = error.code, error.read().decode()[:400]
        return status, body, (time.perf_counter() - begun) * 1000

    def stop(self):
        import signal
        try:
            os.killpg(self.process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        self.process.wait(30)


class Run:
    def __init__(self, root, work, binary, port, api, fillers, native):
        self.project = Project(root, work)
        self.binary, self.port, self.options, self.fillers, self.native = binary, port, ["--api"] if api else [], fillers, native
        self.wrong = 0
        self.rows = []

    def check(self, server, label, value, pages):
        for page in pages:
            x = 7
            status, body, _ = server.get(page, x)
            want = Project.expected(page, value, x)
            ok = status == 200 and body == want
            self.wrong += not ok
            if not ok or page in ("index", "shared"):
                self.rows.append(f"{label}\t{page}\t{status}\t{body[:200]}\t{'same' if ok else 'DIFFERENT, expected ' + want}")

    def run(self):
        self.project.lay(self.fillers)
        if self.native:
            native = self.project.cargo("run", "--offline", "-q", "--", "7")
            self.rows.append(f"native round 1\tindex\t-\t{native}\t{'same' if native == Project.expected('index', 1, 7) else 'FORMULA DIFFERS'}")
        pages = ["index", "shared"] + [f"f{n:02}" for n in range(self.fillers)]
        server = Server(self.project, self.binary, self.port, self.options)
        try:
            self.check(server, "round 1", 1, pages)
            for value in (2, 3):
                self.project.change(value)
                self.check(server, f"round {value} after a change", value, pages)
                self.check(server, f"round {value} again", value, ["index", "shared", "f00"])
        finally:
            server.stop()
        self.project.change(4)
        if self.native:
            native = self.project.cargo("run", "--offline", "-q", "--", "7")
            self.rows.append(f"native round 4\tindex\t-\t{native}\t{'same' if native == Project.expected('index', 4, 7) else 'FORMULA DIFFERS'}")
        server = Server(self.project, self.binary, self.port, self.options)
        try:
            self.check(server, "round 4 after a restart with the seed of the cache", 4, pages)
            self.project.change(3)
            self.check(server, "round 5 back to the code of round 3", 3, pages)
            log = server.text()
        finally:
            server.stop()
        print("\n".join(self.rows))
        print(f"wrong answers: {self.wrong}; restarts of the stock seen in the log: {log.count('stock')}; 'did not fit': {log.count('did not fit')}")
        return self.wrong == 0


if __name__ == "__main__":
    root, work, binary, port, api, fillers, native = sys.argv[1:8]
    Project.TOUCH = len(sys.argv) < 9
    sys.exit(0 if Run(root, work, binary, int(port), api == "api", int(fillers), native == "native").run() else 1)
