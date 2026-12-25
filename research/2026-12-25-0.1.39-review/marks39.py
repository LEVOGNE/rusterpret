import os, re, shutil, subprocess, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from miss38 import Small, M, USER
from probe27 import Gate

class S(Small):
    extra = {}
    def environment(self, base):
        env = super().environment(base); env.update(self.extra); return env

def edit(path, old, new):
    t = path.read_text(); assert old in t, (path, old); path.write_text(t.replace(old, new))

def ext(site, base):
    (base / "ext").mkdir(); shutil.move(site / "a", base / "ext/a")
    edit(site / "Cargo.toml", 'a = { path = "a" }', 'a = { path = "../ext/a" }')
    edit(base / "ext/a/Cargo.toml", 'path = "../m"', 'path = "../../site/m"')
def renamed(site, base):
    edit(site / "Cargo.toml", 'a = { path = "a" }', 'aa = { path = "a", package = "a" }')
    edit(site / "index.rs", "a::use_it()", "aa::use_it()"); 
def workspace(site, base):
    edit(site / "Cargo.toml", "[dependencies]", '[workspace]\nmembers = ["a", "b", "m"]\n\n[dependencies]')
def features(site, base):
    with open(site / "m/Cargo.toml", "a") as f: f.write("\n[features]\nextra = []\n")
    edit(site / "a/Cargo.toml", 'm = { path = "../m" }', 'm = { path = "../m", features = ["extra"] }')
def edition(site, base):
    edit(site / "Cargo.toml", 'edition = "2024"', 'edition = "2021"')
def platform(site, base):
    edit(site / "Cargo.toml", 'b = { path = "b" }\n', '')
    edit(site / "Cargo.toml", "[dependencies]", "[target.'cfg(unix)'.dependencies]\nb = { path = \"b\" }\n\n[dependencies]")
def flagged(site, base):
    (site / ".cargo").mkdir(); (site / ".cargo/config.toml").write_text('[build]\nrustflags = ["-Cmetadata=zz", "--cfg", "noise"]\n')
def linked(site, base):
    os.symlink(site, base / "lnk")
LAYOUTS = {"plain": (None, {}), "a library outside the folder": (ext, {}), "renamed dependency": (renamed, {}), "workspace with members": (workspace, {}), "a feature one library turns on": (features, {}),
           "edition 2021": (edition, {}), "platform dependency": (platform, {}), "-Cmetadata and a cfg in rustflags": (flagged, {}), "RUSTFLAGS in the environment": (None, {"RUSTFLAGS": "--cfg noise"}),
           "__CARGO_DEFAULT_LIB_METADATA": (None, {"__CARGO_DEFAULT_LIB_METADATA": "stable"}), "opt-level 1 for all": ("opt", {})}

def defaults(site, base):
    workspace(site, base)
    with open(site / "m/Cargo.toml", "a") as f: f.write("\n[features]\ndefault = [\"extra\"]\nextra = []\n")
    edit(site / "a/Cargo.toml", 'm = { path = "../m" }', 'm = { path = "../m", default-features = false }')
def members(site, base):
    edit(site / "Cargo.toml", "[dependencies]", '[workspace]\nmembers = ["a", "b", "m"]\ndefault-members = [".", "a"]\n\n[dependencies]')
def optional(site, base):
    edit(site / "Cargo.toml", 'b = { path = "b" }', 'b = { path = "b", optional = true }')
    with open(site / "Cargo.toml", "a") as f: f.write("\n[features]\ndefault = [\"b\"]\n")
def devdeps(resolver):
    def change(site, base):
        with open(site / "m/Cargo.toml", "a") as f: f.write("\n[features]\nextra = []\n")
        edit(site / "Cargo.toml", "[dependencies]", f'[workspace]\nresolver = "{resolver}"\n\n[dev-dependencies]\nm = {{ path = "m", features = ["extra"] }}\n\n[dependencies]')
    return change
def twice(site, base):
    import shutil
    shutil.copytree(site / "m", site / "m2")
    edit(site / "m2/Cargo.toml", 'version = "0.1.0"', 'version = "0.2.0"')
    edit(site / "b/Cargo.toml", 'path = "../m"', 'path = "../m2"')
def extern(site, base):
    with open(site / "m/Cargo.toml", "a") as f: f.write("\n[lib]\ncrate-type = [\"rlib\", \"lib\"]\n")
LAYOUTS.update({"members with default-features = false": (defaults, {}), "default-members": (members, {}), "optional dependency by a default feature": (optional, {}), "dev-dependency with a feature, resolver 1": (devdeps("1"), {}), "dev-dependency with a feature, resolver 2": (devdeps("2"), {}), "two versions of one crate": (twice, {})})

root, work, port, gate_port, binary = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
only = sys.argv[6:]
s = S(root, work, port, binary)
gate = Gate(gate_port, lambda text: "go")
calls = ["m::dynamic(100u8).shown()", "m::mk(100u8)(black_box(200))", "a::use_it()", "b::use_it()"]
for slot, (name, (change, extra)) in enumerate(LAYOUTS.items()):
    if only and not any(o in name for o in only): continue
    for off in ("a", "b"):
        base = work / f"y{slot}{off}"
        profile = f"\n[profile.dev.package.{off}]\noverflow-checks = false\n" + ("\n[profile.dev]\nopt-level = 1\n" if change == "opt" else "")
        site = s.lay(base, {"m": M, "a": USER, "b": USER}, calls, profile, {"a": ["m"], "b": ["m"]})
        if callable(change): change(site, base)
        S.extra = dict(extra)
        env = s.environment(base); env["CARGO_TARGET_DIR"] = str(base / "native")
        done = subprocess.run(["cargo", "run", "--offline", "-v"], cwd=site, env=env, capture_output=True, text=True)
        native = done.stdout.split() if done.returncode == 0 else ["cargo fails: " + done.stderr.strip()[-200:]]
        real = {}
        for line in done.stderr.splitlines():
            found = re.search(r"--crate-name (\w+) .*--crate-type lib", line)
            if found: real[found.group(1)] = ",".join(sorted(re.findall(r"-C ?metadata=(\w+)", line)))
        S.extra = dict(extra, RUSTERPRET_GATE=gate.address, RUSTERPRET_GATE_MARKS="1")
        gate.seen.clear()
        server = s.start(base, site); served = s.ask(len(calls)); s.stop(server)
        told = [t for t in gate.seen if t.startswith("marks")]
        got = dict(part.split("=", 1) for part in told[-1].split()[1:]) if told else {}
        got = {k: ",".join(sorted(v.split(","))) for k, v in got.items()}
        same = all(real.get(k) == v for k, v in got.items()) and bool(got)
        answers = "as cargo run" if native == served else ("REFUSED " + served[0][:150] if all(x.startswith("501") for x in served) else f"WRONG cargo run {native} served {[x[:40] for x in served]}")
        print(f"{name}, {off} off: marks {'the same as cargo run -v' if same else 'DIFFERENT ' + str(got) + ' real ' + str({k: real.get(k) for k in got}) if got else 'none told'}; answers {answers} ({' '.join(native)[:40]})", flush=True)
gate.close()
