import os, re, shutil, subprocess, sys, time
from pathlib import Path


class Probe:
    ROOT = Path(os.environ["TMPDIR"]) / "bp2"
    WRAP = Path(os.environ["TMPDIR"]) / "bp-wrap" / "wrap.sh"
    CRATES = Path(sys.argv[1])
    TOOLCHAIN = '[toolchain]\nchannel = "nightly-2026-11-14"\n'

    def lay(self, name, manifest, config="", extra=None):
        site = self.ROOT / name
        if site.exists():
            shutil.rmtree(site)
        files = {
            "Cargo.toml": manifest,
            "rust-toolchain.toml": self.TOOLCHAIN,
            "index.rs": "pub fn run() -> u8 { a::use_it() + b::use_it() }\n",
            "src/main.rs": 'fn main() { println!("{}", page::run()); }\n',
            "a/Cargo.toml": '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nm = { path = "../m" }\n',
            "a/src/lib.rs": "pub fn use_it() -> u8 { m::pointer::<u8>()(1) }\n",
            "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nm = { path = "../m" }\n',
            "b/src/lib.rs": "pub fn use_it() -> u8 { m::pointer::<u8>()(1) }\n",
            "m/Cargo.toml": '[package]\nname = "m"\nversion = "0.1.0"\nedition = "2024"\n\n[features]\nextra = []\n',
            "m/src/lib.rs": "pub fn pointer<T: Into<u8> + Copy>() -> fn(T) -> u8 { |t| t.into() }\n",
            ".cargo/config.toml": f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.CRATES}"\n' + config,
        }
        files.update(extra or {})
        for path, text in files.items():
            file = site / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(text)
        return site

    def marks(self, text):
        found = {}
        for line in text.splitlines():
            name = re.search(r"--crate-name (\S+)", line)
            mark = re.search(r"-C metadata=([0-9a-f]+)", line)
            kind = re.search(r"--crate-type (\S+)", line)
            if name and mark:
                found[f"{name.group(1)} {kind.group(1) if kind else '?'}"] = mark.group(1)
        return found

    def real(self, site, arguments):
        target = site / "target-real"
        ran = subprocess.run(["cargo", "build", "-v", "--offline", *arguments], cwd=site, capture_output=True, text=True,
                             env=dict(os.environ, CARGO_TARGET_DIR=str(target)))
        return ran.returncode, self.marks(ran.stderr), ran.stderr

    def dry(self, site, arguments):
        target = site / "target-dry"
        log = site / "dry.log"
        log.write_text("")
        began = time.monotonic()
        ran = subprocess.run(["cargo", "build", "--offline", *arguments], cwd=site, capture_output=True, text=True,
                             env=dict(os.environ, CARGO_TARGET_DIR=str(target), RUSTC_WRAPPER=str(self.WRAP), WRAP_LOG=str(log)))
        taken = time.monotonic() - began
        found = {}
        for line in log.read_text().splitlines():
            name, kind, mark = (line.split(" ") + ["", ""])[:3]
            found[f"{name} {kind}"] = mark
        return ran.returncode, found, taken, ran.stderr

    def compare(self, name, manifest, config="", extra=None, arguments=()):
        site = self.lay(name, manifest, config, extra)
        code, real, told = self.real(site, arguments)
        dry_code, dry, taken, dry_told = self.dry(site, arguments)
        same = real == dry and bool(real)
        print(f"{name}: real exit {code}, {len(real)} units; dry exit {dry_code}, {len(dry)} units in {taken:.2f} s; {'SAME' if same else 'DIFFERENT'}")
        if not same:
            for key in sorted(set(real) | set(dry)):
                print(f"    {key}: real {real.get(key)} dry {dry.get(key)}")
            print("    dry stderr:", dry_told.strip().splitlines()[-3:])
        return real


BASE = '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\n\n[lib]\npath = "index.rs"\n\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\nm = { path = "m" }\n'
probe = Probe()
base = probe.compare("base", BASE)
probe.compare("feature", BASE.replace('m = { path = "m" }', 'm = { path = "m", features = ["extra"] }'))
probe.compare("profile", BASE + "\n[profile.dev.package.a]\nopt-level = 3\noverflow-checks = false\n")
probe.compare("rustflags", BASE, config='\n[build]\nrustflags = ["-C", "debug-assertions=off"]\n')
probe.compare("registry", BASE + 'strsim = "=0.11.1"\n')
probe.compare("release", BASE, arguments=("--release",))
probe.compare("target-host", BASE, arguments=("--target", "x86_64-unknown-linux-gnu"))
moved = probe.compare("elsewhere/deep/base", BASE)
print("two places:", "SAME" if moved == base else "DIFFERENT")
script = {
    "s/Cargo.toml": '[package]\nname = "s"\nversion = "0.1.0"\nedition = "2024"\nbuild = "build.rs"\n',
    "s/build.rs": 'fn main() { std::fs::write(std::env::var("PROBE_RAN").unwrap(), "ran").unwrap(); }\n',
    "s/src/lib.rs": "pub fn s() -> u8 { 1 }\n",
}
site = probe.lay("script", BASE + 's = { path = "s" }\n', extra=script)
ran_file = site / "ran.txt"
os.environ["PROBE_RAN"] = str(ran_file)
code, dry, taken, told = probe.dry(site, ())
print(f"build script: dry exit {code}, units {sorted(dry)}, the script ran: {ran_file.exists()}")
print("    ", told.strip().splitlines()[-4:])
macro = {
    "p/Cargo.toml": '[package]\nname = "p"\nversion = "0.1.0"\nedition = "2024"\n\n[lib]\nproc-macro = true\n',
    "p/src/lib.rs": 'use proc_macro::TokenStream;\n#[proc_macro]\npub fn touch(_: TokenStream) -> TokenStream { std::fs::write(std::env::var("PROBE_RAN").unwrap(), "ran").unwrap(); TokenStream::new() }\n',
    "index.rs": "p::touch!();\npub fn run() -> u8 { a::use_it() + b::use_it() }\n",
}
site = probe.lay("macro", BASE + 'p = { path = "p" }\n', extra=macro)
ran_file = site / "ran.txt"
os.environ["PROBE_RAN"] = str(ran_file)
code, dry, taken, told = probe.dry(site, ())
print(f"proc macro: dry exit {code}, units {sorted(dry)}, the macro ran: {ran_file.exists()}")
graph = subprocess.run(["cargo", "build", "--unit-graph", "-Z", "unstable-options", "--offline"], cwd=probe.ROOT / "base", capture_output=True, text=True)
print("unit graph names a mark:", "metadata" in graph.stdout, "| keys of a unit:", sorted(__import__("json").loads(graph.stdout)["units"][0].keys()))
