import importlib.util
import subprocess
from pathlib import Path

location = Path(__file__).with_name("probe-mac.py")
spec = importlib.util.spec_from_file_location("macprobe", location)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
fixture = module.Probe.candidate / "research/2026-12-09-local-libraries/project"
for label, declaration in [
    ("static", 'name = "c", kind = "static"'),
    ("whole", 'name = "c", kind = "static", modifiers = "+whole-archive"'),
    ("verbatim", 'name = "c", modifiers = "+verbatim"'),
    ("dylib", 'name = "c", kind = "dylib"'),
    ("plain", 'name = "c"'),
    ("library", 'name = "m", kind = "static"'),
]:
    page = f'#[link({declaration})]\nunsafe extern "C" {{}}\n'
    main = 'pub fn run() -> i32 { mylib::value() }\n'
    project = module.Probe(f"kind-check-{label}", main if label == "library" else page + main,
        '\n[dependencies]\nmylib = { path = "mylib" }\n')
    project.put("mylib/Cargo.toml", '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n')
    project.put("mylib/src/lib.rs", (page if label == "library" else "") + 'pub fn value() -> i32 { 1 }\n')
    with project as probe:
        probe.compare(f"Darwin kind {label}")
        if label == "verbatim":
            result = subprocess.run(["cargo", probe.toolchain, "rustc", "--offline", "--bin", "probe-page",
                "--target-dir", probe.work / "native-link-trace", "--", "--print", "link-args"],
                cwd=probe.site, env=probe.env, text=True, capture_output=True, timeout=90)
            print("native rustc link arguments", result.returncode, result.stdout, result.stderr, flush=True)
