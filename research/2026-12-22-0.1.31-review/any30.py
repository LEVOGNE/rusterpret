import json
import os
import re
import shutil
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Any:
    THROWN = '''
pub struct Own(pub i32);

pub fn any_u8() -> i32 {
    std::panic::panic_any(7u8)
}

pub fn any_string() -> i32 {
    std::panic::panic_any(String::from("a string"))
}

pub fn any_str() -> i32 {
    std::panic::panic_any("a literal")
}

pub fn any_own() -> i32 {
    std::panic::panic_any(Own(3))
}

pub fn any_boxed() -> i32 {
    let boxed: Box<dyn std::error::Error + Send + Sync> = Box::from("boxed");
    std::panic::panic_any(boxed)
}

pub fn any_generic<T: Send + 'static>(value: T) -> i32 {
    std::panic::panic_any(value)
}

#[track_caller]
pub fn tracked() -> i32 {
    std::panic::panic_any(1i32)
}

pub fn relay() -> i32 {
    tracked()
}

pub fn caught_then() -> i32 {
    let first = std::panic::catch_unwind(|| {
        std::panic::panic_any(1u8)
    });
    if first.is_err() {
        std::panic::panic_any(2u16)
    }
    0
}

pub fn caught_text() -> i32 {
    let first = std::panic::catch_unwind(|| {
        std::panic::panic_any(1u8)
    });
    if first.is_err() {
        panic!("a text after a payload")
    }
    0
}

pub struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        std::panic::panic_any(9u8)
    }
}

pub fn in_drop() -> i32 {
    let _loud = Loud;
    panic!("first")
}

pub fn resumed() -> i32 {
    let payload = std::panic::catch_unwind(|| {
        std::panic::panic_any(5u8)
    })
    .unwrap_err();
    std::panic::resume_unwind(payload)
}

pub fn resumed_fresh() -> i32 {
    std::panic::resume_unwind(Box::new(6u8))
}

pub fn text() -> i32 {
    panic!("a text in the crate")
}

pub fn in_std() -> i32 {
    let cell = std::cell::RefCell::new(1);
    let held = cell.borrow_mut();
    let again = *cell.borrow_mut();
    drop(held);
    again
}
pub fn pointed() -> i32 {
    let chosen: fn() -> i32 = tracked;
    chosen()
}

macro_rules! thrower {
    () => {
        std::panic::panic_any(8u8)
    };
}

pub fn by_macro() -> i32 {
    thrower!()
}

pub fn by_closure() -> i32 {
    let thrown = || -> i32 { std::panic::panic_any(8u8) };
    thrown()
}

pub fn hooked() -> i32 {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("panicked at {}:\nfrom the hook", info.location().unwrap());
    }));
    std::panic::panic_any(3u8)
}
'''
    CASES = ["any_u8", "any_string", "any_str", "any_own", "any_boxed", "generic", "tracked", "relay", "caught_then", "caught_text", "in_drop", "resumed", "resumed_fresh", "text", "in_std", "fake", "fake_far", "page_any", "page_caught", "pointed", "by_macro", "by_closure", "hooked", "page_tracked", "page_relay", "page_macro", "page_closure", "page_pointed"]
    MANIFEST = '[package]\nname = "anyed"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nmylib = { path = "mylib" }\nrusterpret-test-faulty = "=0.1.0"\n'
    MAIN = 'fn main() {\n    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    println!("{}", anyed::run(x));\n}\n'

    def __init__(self, root, work):
        self.root, self.work = Path(root), Path(work).resolve()
        self.site, self.home = self.work / "site", self.work / "home"

    def page(self, source):
        arms = []
        for number, case in enumerate(self.CASES):
            if case == "generic":
                call = f"{source}::any_generic(vec![1u8, 2])"
            elif case == "fake":
                call = "crate::std::panicking::panic_with_hook(1, 2)"
            elif case == "fake_far":
                call = "crate::std::panicking::panic_with_hook(1, 0x7fff_ffff_f000)"
            elif case == "page_any":
                call = "::std::panic::panic_any(4u8)"
            elif case in ("page_tracked", "page_relay", "page_macro", "page_closure", "page_pointed"):
                call = f"{case}()"
            elif case == "page_caught":
                call = f"{{ let _ = ::std::panic::catch_unwind(|| {source}::any_u8()); {source}::any_own() }}"
            else:
                call = f"{source}::{case}()"
            arms.append(f"        {number} => {call},\n")
        return ("pub mod std {\n    pub mod panicking {\n        pub fn panic_with_hook(first: u64, second: u64) -> i32 {\n            let kept = (first, second);\n            let _ = kept;\n            SOURCE::any_u8()\n        }\n    }\n}\n\n"
                "#[track_caller]\nfn page_tracked() -> i32 {\n    ::std::panic::panic_any(1i32)\n}\n\nfn page_relay() -> i32 {\n    page_tracked()\n}\n\nmacro_rules! page_thrower {\n    () => {\n        ::std::panic::panic_any(8u8)\n    };\n}\n\nfn page_macro() -> i32 {\n    page_thrower!()\n}\n\nfn page_closure() -> i32 {\n    let thrown = || -> i32 { ::std::panic::panic_any(8u8) };\n    thrown()\n}\n\nfn page_pointed() -> i32 {\n    let chosen: fn() -> i32 = page_tracked;\n    chosen()\n}\n\n"
                "pub fn run(x: i32) -> i32 {\n    match x {\n" + "".join(arms) + "        _ => 0,\n    }\n}\n").replace("SOURCE", source)

    def lay(self):
        files = {"Cargo.toml": self.MANIFEST, "index.rs": self.page("rusterpret_test_faulty"), "local.rs": self.page("mylib"), "src/main.rs": self.MAIN,
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "mylib/Cargo.toml": '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n', "mylib/src/lib.rs": self.THROWN.lstrip("\n")}
        for name, text in files.items():
            (self.site / name).parent.mkdir(parents=True, exist_ok=True)
            (self.site / name).write_text(text)
        vendor = self.home / "vendor/rusterpret-test-faulty-0.1.0"
        shutil.copytree(self.root / "tests/crates/rusterpret-test-faulty-0.1.0", vendor)
        sums = vendor / ".cargo-checksum.json"
        if sums.exists():
            sums.write_text(json.dumps({"files": {}, "package": json.loads(sums.read_text())["package"]}))
        source = vendor / "src/lib.rs"
        source.write_text(source.read_text() + self.THROWN)
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.home / "vendor"}"\n')
        self.cargo(["generate-lockfile", "--offline"])

    def environment(self):
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "RUST_BACKTRACE"))}
        environment.update(CARGO_HOME=str(self.home), RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="t")
        return environment

    def cargo(self, arguments):
        return subprocess.run(["cargo", *arguments], cwd=self.site, env=self.environment(), capture_output=True, text=True)

    def native(self, local):
        index = self.site / "index.rs"
        kept = index.read_text()
        if local:
            index.write_text((self.site / "local.rs").read_text())
        found = {}
        try:
            self.cargo(["build", "--offline", "-q"])
            for number, case in enumerate(self.CASES):
                done = self.cargo(["run", "--offline", "-q", "--", str(number)])
                lines = [line for line in done.stderr.splitlines() if not line.startswith("note: ")]
                found[case] = (done.returncode, "\n".join(lines))
        finally:
            index.write_text(kept)
        return found

    def serve(self, binary, port, api):
        log = self.work / f"server-{Path(binary).name}-{api}.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=self.environment(), start_new_session=True)
        found = {}
        try:
            while "\nhttp://" not in log.read_text() and "\napi http://" not in log.read_text():
                if server.poll() is not None:
                    raise SystemExit(log.read_text())
                time.sleep(0.05)
            for page in ("", "local"):
                for number, case in enumerate(self.CASES):
                    try:
                        with urllib.request.urlopen(f"http://127.0.0.1:{port}/{page}?x={number}", timeout=120) as reply:
                            status, body = reply.status, reply.read().decode()
                    except urllib.error.HTTPError as error:
                        status, body = error.code, error.read().decode()
                    data = None
                    if api:
                        request = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/run", data=json.dumps({"page": f"/{page}", "arguments": {"x": number}}).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
                        with urllib.request.urlopen(request, timeout=120) as reply:
                            data = json.loads(reply.read()).get("error")
                    found[(page or "crate", case)] = (status, body, data)
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        return found, log.read_text()


class Run:
    PLACE = re.compile(r"panicked at ([^\n]*?):(\d+):(\d+):\n(.*)", re.S)

    def __init__(self, root, work, port, old, new):
        self.project = Any(root, work)
        self.port, self.old, self.new = port, old, new

    def native_place(self, text):
        parts = text.split("panicked at ")
        found = self.PLACE.search("panicked at " + parts[-1]) if len(parts) > 1 else None
        if not found:
            return None
        return (Path(found.group(1)).name, found.group(2), found.group(3), found.group(4).strip().splitlines()[0] if found.group(4).strip() else "")

    def run(self):
        project = self.project
        project.lay()
        natives = {"crate": project.native(False), "local": project.native(True)}
        outside = [str(project.home), str(project.work), os.path.expanduser("~")]
        wrong = 0
        for api in (False, True):
            new, new_log = project.serve(self.new, self.port, api)
            old, _ = project.serve(self.old, self.port, api)
            print(f"\n== {'with' if api else 'without'} --api")
            for (page, case), (status, body, data) in new.items():
                code, native = natives[page][case]
                want = self.native_place(native)
                got = self.native_place(body)
                same_old = old[(page, case)][:2] == (status, body)
                if want is None:
                    verdict = "native: no panic line" if got is None else "PLACE WITHOUT A NATIVE ONE"
                elif got is None:
                    verdict = "NO PLACE"
                else:
                    verdict = "same place and text" if (got[0], got[1], got[2], got[3]) == want or (got[0] == "local.rs" and want[0] == "index.rs" and got[1:] == want[1:]) else f"DIFFERENT, native {want}"
                if "PLACE" in verdict or "DIFFERENT" in verdict:
                    wrong += 1
                leak = [path for path in outside if api and path in json.dumps([body, data])]
                location = (data or {}).get("location")
                shown = body.replace("\n", " | ")[:150]
                if not same_old:
                    print(f"   0.1.29: {old[(page, case)][0]} {old[(page, case)][1].replace(chr(10), ' | ')[:150]!r}")
                print(f"{page} {case}: {status} {shown!r}; {verdict}; as 0.1.29: {same_old}; location {location}{'; LEAKS ' + str(leak) if leak else ''}; native exit {code}, panics printed {native.count('panicked at ')}")
                wrong += bool(leak)
            internal = new_log.count("internal")
            print(f"log lines with 'internal': {internal}")
            wrong += internal
        print(f"\nwrong: {wrong}")
        return wrong == 0


if __name__ == "__main__":
    root, work, port, old, new = sys.argv[1:6]
    sys.exit(0 if Run(root, work, int(port), old, new).run() else 1)
