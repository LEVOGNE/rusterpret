import glob
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from probe27 import Server


class Placed:
    REAL = os.path.realpath(subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, cwd=os.environ.get("PROBE_TREE", ".")).stdout.strip())
    LIBRARY = "lib/rustlib/src/rust/library"

    def __init__(self, work, port, binaries):
        self.work, self.port, self.binaries = Path(work), port, binaries

    def pages(self):
        real, shown = self.REAL, "<toolchain>"
        core = f"{self.LIBRARY}/core/src/lib.rs"
        wrong = real[:-1] + ("x" if real[-1] != "x" else "y")
        rlib = sorted(glob.glob(f"{real}/lib/rustlib/x86_64-unknown-linux-gnu/lib/libcore-*.rlib"))[0][len(real) + 1:]
        text = lambda path: f'pub fn run(x: i32) -> usize {{\n    include_str!("{path}").len() + x as usize\n}}\n'
        data = lambda path: f'pub fn run(x: i32) -> usize {{\n    include_bytes!("{path}").len() + x as usize\n}}\n'
        module = lambda path: f'#[path = "{path}"]\nmod inner;\n\npub fn run(x: i32) -> i32 {{\n    x\n}}\n'
        taken = lambda path: f'pub fn run(x: i32) -> i32 {{\n    include!("{path}");\n    x\n}}\n'
        pages = {
            "p_text": text(f"{shown}/{core}"), "p_bytes": data(f"{shown}/{core}"), "p_mod": module(f"{shown}/{self.LIBRARY}/core/src/unit.rs"), "p_include": taken(f"{shown}/{self.LIBRARY}/core/src/unit.rs"),
            "p_missing": text(f"{shown}/{self.LIBRARY}/core/src/nothing.rs"),
            "p_rustc": data(f"{shown}/bin/rustc"), "p_rustd": data(f"{shown}/bin/rustd"), "p_rustc_text": text(f"{shown}/bin/rustc"), "p_rustd_text": text(f"{shown}/bin/rustd"),
            "p_rlib": data(f"{shown}/{rlib}"), "p_rlib_wrong": data(f"{shown}/{rlib[:-6]}0.rlib"),
            "p_up": text(f"{shown}/../../settings.toml"), "p_up_wrong": text(f"{shown}/../../settingz.toml"),
            "p_deep": text(f"{shown}/{self.LIBRARY}/../../../../../../../settings.toml"), "p_deep_wrong": text(f"{shown}/{self.LIBRARY}/../../../../../../../settingz.toml"),
            "p_prefixed": text(f"x/{shown}/{core}"), "p_dotted": text(f"{shown}/{self.LIBRARY}/core/../core/src/lib.rs"),
            "p_own": text(f"{shown}/own.txt"), "p_own_mod": module(f"{shown}/part.rs"),
            "r_text": text(f"{real}/{core}"), "r_text_wrong": text(f"{wrong}/{core}"), "r_bytes": data(f"{real}/{core}"), "r_bytes_wrong": data(f"{wrong}/{core}"),
            "r_mod": module(f"{real}/{self.LIBRARY}/core/src/unit.rs"), "r_mod_wrong": module(f"{wrong}/{self.LIBRARY}/core/src/unit.rs"),
            "r_include": taken(f"{real}/{self.LIBRARY}/core/src/unit.rs"), "r_include_wrong": taken(f"{wrong}/{self.LIBRARY}/core/src/unit.rs"),
            "r_error": f'compile_error!("{real}/{core}");\npub fn run(x: i32) -> i32 {{\n    x\n}}\n',
            "t_const": f'const PLACE: &str = "{shown}/lib/a.rs {real}/b";\n\npub fn run(x: i32) -> String {{\n    println!("{{PLACE}}");\n    format!("{{PLACE}} {{x}} {{}}", file!())\n}}\n',
            "t_panic": f'pub fn run(x: i32) -> i32 {{\n    if x > 0 {{\n        panic!("{shown}/lib/rustlib/src/rust/library/core/src/x.rs:1:1 and {real}/y");\n    }}\n    x\n}}\n',
            "d_method": "pub fn run(x: i32) -> i32 {\n    let mut kept: Vec<i32> = Vec::new();\n    kept.push(x, 2);\n    x\n}\n",
            "d_bound": "pub fn run(x: i32) -> i32 {\n    let text = String::new();\n    let copied: [String; 2] = [text; 2];\n    std::thread::spawn(|| std::rc::Rc::new(1));\n    x + copied.len() as i32\n}\n",
            "d_warn": "pub fn run(x: i32) -> i32 {\n    let kept: Vec<i32> = Vec::with_capacity(2);\n    kept.iter().map(|one| one + 1);\n    x\n}\n",
            "q_step": "pub fn run(x: i32) -> i32 {\n    (0..10).step_by(x as usize - 3).count() as i32\n}\n",
            "q_unwrap": "pub fn run(x: i32) -> i32 {\n    let none: Option<i32> = if x > 0 { None } else { Some(1) };\n    none.unwrap()\n}\n",
            "q_refcell": "pub fn run(x: i32) -> i32 {\n    let cell = std::cell::RefCell::new(x);\n    let _held = cell.borrow_mut();\n    *cell.borrow_mut()\n}\n",
            "q_slice": "pub fn run(x: i32) -> i32 {\n    let mut kept = vec![1, 2, 3];\n    kept.copy_from_slice(&[x]);\n    kept[0]\n}\n",
            "q_caught": "pub fn run(x: i32) -> String {\n    let caught = std::panic::catch_unwind(|| {\n        let kept = vec![1, 2, 3];\n        kept.chunks(x as usize - 3).count()\n    });\n    let place = std::panic::Location::caller();\n    format!(\"{} {} {}\", caught.is_err(), place.file(), std::any::type_name::<Vec<std::string::String>>())\n}\n",
            "q_trace": "pub fn run(x: i32) -> String {\n    let trace = std::backtrace::Backtrace::force_capture();\n    format!(\"{x} {trace}\")\n}\n",
        }
        pages.update({
            "a_text": text(f"/{shown}/{core}"), "a_bytes": data(f"/{shown}/{core}"), "a_mod": module(f"/{shown}/{self.LIBRARY}/core/src/unit.rs"),
            "a_missing": text(f"/{shown}/{self.LIBRARY}/core/src/nothing.rs"),
            "a_rustc": data(f"/{shown}/bin/rustc"), "a_rustd": data(f"/{shown}/bin/rustd"),
            "a_up": text(f"/{shown}/../../settings.toml"), "a_up_wrong": text(f"/{shown}/../../settingz.toml"),
            "a_home": text("/<cargo-home>/config.toml"), "a_home_wrong": text("/<cargo-home>/confih.toml"),
            "a_out": text("/<outside>/etc/hostname"), "a_cache": text("/<cache>/x"), "a_copy": text("/<copy>/Cargo.toml"),
            "o_loud": '#[path = "<toolchain>/loud.rs"]\nmod loud;\n\npub fn run(x: i32) -> String {\n    loud::place(x - 3)\n}\n',
            "o_loud_panic": '#[path = "<toolchain>/loud.rs"]\nmod loud;\n\npub fn run(x: i32) -> String {\n    loud::place(x - 9)\n}\n',
            "o_wrong": '#[path = "<toolchain>/bad.rs"]\nmod bad;\n\npub fn run(x: i32) -> i32 {\n    bad::value() + x\n}\n',
        })
        return pages

    def lay(self, site):
        (site / "<toolchain>").mkdir(parents=True, exist_ok=True)
        (site / "<toolchain>/own.txt").write_text("own text")
        (site / "<toolchain>/part.rs").write_text("pub fn part() {}\n")
        (site / "<toolchain>/loud.rs").write_text('pub fn place(x: i32) -> String {\n    if x < 0 {\n        panic!("loud in {}", file!());\n    }\n    format!("{} {}", file!(), std::panic::Location::caller().file())\n}\n')
        (site / "<toolchain>/bad.rs").write_text('pub fn value() -> i32 {\n    let unused = 1;\n    "text"\n}\n')
        (site / "mylib/src").mkdir(parents=True, exist_ok=True)

    def clean(self, text, page):
        text = re.sub(r"thread '([^']*)' \(\d+\)", r"thread '\1' (N)", text)
        return text

    def play(self, tag, binary, api):
        pages = self.pages()
        server = Server(self.work / f"{tag}-{'api' if api else 'plain'}", binary, self.port, {f"{name}.rs": text for name, text in pages.items()}, ["--api"] if api else [])
        self.lay(server.site)
        answers = {}
        try:
            for name in pages:
                reply = server.get(f"/{name}?x=3")
                entry = {"get": [reply["status"], reply["headers"], reply["body"]]}
                if api:
                    entry["run"] = server.api("run", {"page": f"/{name}", "arguments": {"x": 3}})
                    entry["describe"] = server.api("describe", {"page": f"/{name}"})
                answers[name] = json.loads(self.clean(json.dumps(entry), name))
            log = self.clean(server.text(), "")
        finally:
            server.stop()
        return answers, log, server.work

    @staticmethod
    def neutral(entry, own, other):
        text = json.dumps(entry)
        for name in (own, other):
            text = text.replace(name, "PAGE")
        return text

    def holds(self, folder):
        found = []
        real = self.REAL.encode()
        for path in folder.rglob("*"):
            if path.is_file() and real in path.read_bytes():
                found.append(str(path.relative_to(folder)))
        return found

    def run(self):
        real = self.REAL
        print(f"toolchain: {real}")
        results = {}
        for tag, binary in self.binaries:
            for api in (False, True):
                results[(tag, api)] = self.play(tag, binary, api)
        old, new = self.binaries[0][0], self.binaries[1][0]
        print(f"\n== without --api, {old} against {new}")
        a, b = results[(old, False)], results[(new, False)]
        differing = [name for name in a[0] if a[0][name] != b[0][name]]
        strip = lambda log: [re.sub(r" in \d+ ms| X-Rusterpret-Steps=\d+", "", line) for line in log.splitlines() if "serving" not in line and not line.startswith("http://")]
        print(f"answers differing: {differing}; server output the same apart from times and steps: {strip(a[1]) == strip(b[1])} ({len(strip(a[1]))} lines)")
        for name in differing[:6]:
            print("  ", old, json.dumps(a[0][name])[:500])
            print("  ", new, json.dumps(b[0][name])[:500])
        for tag in (old, new):
            answers, log, work = results[(tag, True)]
            print(f"\n== with --api, {tag}")
            leaks = [name for name, entry in answers.items() if real in json.dumps(entry) and not name.startswith(("r_", "t_"))]
            echoed = [name for name, entry in answers.items() if json.dumps(entry).count(real) > self.pages()[name].count(real) * 40]
            print(f"answers that hold the real path of the toolchain without having written it: {leaks}")
            print(f"lines of the server output with the real path: {sum(1 for line in log.splitlines() if real in line)}; from pages that wrote it themselves: {sum(1 for line in log.splitlines() if real in line and ('r_' in line or 't_' in line or 'rust/library/core/src/lib.rs' in line or '/b' in line or '/y' in line))}")
            for name, entry in answers.items():
                status, _, body = entry["get"]
                print(f"  {name}: {status} {body[:150]!r}")
            pairs = [("a_rustc", "a_rustd"), ("a_up", "a_up_wrong"), ("a_home", "a_home_wrong"), ("p_rustc", "p_rustd"), ("p_rustc_text", "p_rustd_text"), ("p_rlib", "p_rlib_wrong"), ("p_up", "p_up_wrong"), ("p_deep", "p_deep_wrong"), ("r_text", "r_text_wrong"), ("r_bytes", "r_bytes_wrong"), ("r_mod", "r_mod_wrong"), ("r_include", "r_include_wrong"), ("p_text", "p_missing")]
            wrong = real[:-1] + ("x" if real[-1] != "x" else "y")
            for right, guess in pairs:
                left = self.neutral(answers[right], right, guess).replace(real, "ROOT").replace("rustc", "NAME").replace("settings", "NAME").replace("config.toml", "NAME")
                other = self.neutral(answers[guess], right, guess).replace(wrong, "ROOT").replace("rustd", "NAME").replace("settingz", "NAME").replace("confih.toml", "NAME")
                other = re.sub(r"libcore-[0-9a-f]+\.rlib", "LIB", other)
                left = re.sub(r"libcore-[0-9a-f]+\.rlib", "LIB", left)
                print(f"  oracle {right} / {guess}: {'the same answer' if left == other else 'DIFFERENT'}")
                log_right = [re.sub(r" in \d+ ms", "", line).replace(right, "PAGE").replace(real, "ROOT") for line in log.splitlines() if right + "." in line or f"/{right}" in line]
                log_guess = [re.sub(r" in \d+ ms", "", line).replace(guess, "PAGE").replace(wrong, "ROOT") for line in log.splitlines() if guess + "." in line or f"/{guess}" in line]
                if [l for l in log_right if "prepared" in l] != [l for l in log_guess if "prepared" in l]:
                    print(f"    log lines differ: {log_right[:2]} / {log_guess[:2]}")
            cache = work / "cache"
            for folder in sorted(cache.iterdir()):
                held = self.holds(folder)
                print(f"  cache {folder.name}: {len(list(folder.rglob('*')))} entries, files holding the real path: {len(held)} {held[:5]}")
        print("\n== with --api, a page beside: diagnostics of the library")
        for name in ("d_method", "d_bound", "d_warn", "q_step", "q_unwrap", "q_caught", "q_trace"):
            for tag in (old, new):
                print(f"  {tag} {name}: {results[(tag, True)][0][name]['get'][2][:900]!r}")
        with open(self.work / "answers.json", "w") as kept:
            json.dump({f"{tag}-{'api' if api else 'plain'}": value[0] for (tag, api), value in results.items()}, kept, indent=1)
        for (tag, api), value in results.items():
            (self.work / f"log-{tag}-{'api' if api else 'plain'}.txt").write_text(value[1])


if __name__ == "__main__":
    Placed(sys.argv[1], int(sys.argv[2]), [pair.split("=", 1) for pair in sys.argv[3:5]]).run()
