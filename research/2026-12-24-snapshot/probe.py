import json, os, subprocess, sys, re, pathlib


class Probe:
    CARGO = os.path.expanduser("~/.rustup/toolchains/nightly-2026-11-14-x86_64-unknown-linux-gnu/bin/cargo")
    TARGET = "x86_64-unknown-linux-gnu"

    def __init__(self, base):
        self.base = pathlib.Path(base)
        self.proj = self.base / "above/proj"
        self.priv = self.base / "priv"
        self.home = self.base / "home"

    def lay(self):
        w = lambda p, t: (p.parent.mkdir(parents=True, exist_ok=True), p.write_text(t))
        w(self.proj / "Cargo.toml", '[package]\nname="page"\nversion="0.1.0"\nedition="2024"\n[dependencies]\ndep={path="dep"}\n')
        w(self.proj / "src/lib.rs", 'pub fn run()->String{format!("{} {} {} {} {}",cfg!(probe),cfg!(upper),cfg!(homed),env!("REL"),option_env!("HOMEREL").unwrap_or("-"))}\n')
        w(self.proj / "src/main.rs", 'fn main(){println!("{}",page::run());}\n')
        w(self.proj / "dep/Cargo.toml", '[package]\nname="dep"\nversion="0.1.0"\nedition="2024"\n')
        w(self.proj / "dep/src/lib.rs", "pub fn v()->i32{1}\n")
        w(self.proj / ".cargo/config.toml", '[env]\nREL = { value = "data/x", relative = true }\n\n[target.x86_64-unknown-linux-gnu]\nrustflags = ["--cfg", "probe"]\n')
        w(self.base / "above/.cargo/config.toml", '[target.\'cfg(unix)\']\nrustflags = ["--cfg", "upper"]\n\n[profile.dev]\nopt-level = 1\n\n[build]\ndep-info-basedir = "base"\n')
        w(self.home / "config.toml", '[env]\nHOMEREL = { value = "h/y", relative = true }\n\n[term]\nquiet = false\n')

    def cargo(self, args, cwd, extra=None, home=True):
        env = {k: v for k, v in os.environ.items() if not k.startswith("CARGO_") and k != "RUSTFLAGS"}
        if home:
            env["CARGO_HOME"] = str(self.home)
        env.update(extra or {})
        return subprocess.run([self.CARGO, *args], cwd=cwd, env=env, capture_output=True, text=True)

    def snapshot(self, absolute, extra=None):
        shown = self.cargo(["-Zunstable-options", "config", "get", "--show-origin"], self.proj, extra).stdout
        lines = []
        for line in shown.splitlines():
            if line.startswith("#"):
                continue
            origin = re.search(r" # (.*)$", line)
            body = line[: origin.start()] if origin else line
            lines.append((body, origin.group(1) if origin else None))
        if absolute:
            relative = {}
            for body, origin in lines:
                found = re.match(r"env\.(\w+)\.relative = true", body)
                if found:
                    relative[found.group(1)] = origin
            out = []
            for body, origin in lines:
                found = re.match(r'env\.(\w+)\.(relative|value) = (.*)', body)
                if found and found.group(1) in relative:
                    if found.group(2) == "relative":
                        out.append(f"env.{found.group(1)}.relative = false")
                    else:
                        base = pathlib.Path(relative[found.group(1)]).parent.parent
                        out.append(f"env.{found.group(1)}.value = {json.dumps(str(base / json.loads(found.group(3))))}")
                    continue
                found = re.match(r'build\.dep-info-basedir = (.*)', body)
                if found:
                    base = pathlib.Path(origin).parent.parent
                    out.append(f"build.dep-info-basedir = {json.dumps(str(base / json.loads(found.group(1))))}")
                    continue
                out.append(body)
            def named(body):
                key = body.split(" = ")[0].split(" ")[0]
                return "CARGO_" + re.sub(r"[.\-]", "_", key).upper()
            given = set((extra or {}).keys())
            out = [body for body in out if "=" not in body or named(body) not in given]
            text = "\n".join(out) + "\n"
        else:
            text = "\n".join(body for body, _ in lines) + "\n"
        (self.priv / "snapshot.toml").write_text(text)
        return text

    def both(self, name, args, extra=None):
        manifest = str(self.proj / "Cargo.toml")
        alive = self.cargo(args, self.proj, extra)
        frozen = self.cargo([*args, "--manifest-path", manifest, "--config", "snapshot.toml"], self.priv, extra)
        same = alive.stdout == frozen.stdout and alive.returncode == frozen.returncode
        print(f"{name}: alive exit {alive.returncode}, snapshot exit {frozen.returncode}, stdout {'same' if same else 'DIFFERENT'}")
        if not same:
            a, b = alive.stdout[:4000], frozen.stdout[:4000]
            at = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
            print("   alive:", a[max(0, at - 60): at + 100].replace(str(self.base), "<base>"))
            print("   snap :", b[max(0, at - 60): at + 100].replace(str(self.base), "<base>"))
            print("   stderr:", frozen.stderr[-300:].replace(str(self.base), "<base>"))
        return alive, frozen


p = Probe(sys.argv[1])
p.lay()
print(p.cargo(["generate-lockfile", "--offline"], p.proj).returncode, "lockfile")
text = p.snapshot(True)
print(text.replace(str(p.base), "<base>"))
p.both("unit-graph", ["check", "-Zunstable-options", "--unit-graph", "--offline", "--lib", "--target", p.TARGET])
p.both("metadata", ["metadata", "--format-version", "1", "--offline", "--filter-platform", p.TARGET])
p.both("metadata --frozen", ["metadata", "--format-version", "1", "--frozen"])
p.both("run", ["run", "-q", "--offline"])
print("--- environment of the server, the snapshot taken with the same environment")
for name, args, extra in [
    ("RUSTFLAGS", ["run", "-q", "--offline"], {"RUSTFLAGS": "--cfg homed"}),
    ("CARGO_BUILD_RUSTFLAGS", ["run", "-q", "--offline"], {"CARGO_BUILD_RUSTFLAGS": "--cfg homed"}),
    ("CARGO_TARGET_<triple>_RUSTFLAGS", ["run", "-q", "--offline"], {"CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS": "--cfg homed"}),
    ("CARGO_PROFILE_DEV_OPT_LEVEL", ["check", "-Zunstable-options", "--unit-graph", "--offline", "--lib", "--target", p.TARGET], {"CARGO_PROFILE_DEV_OPT_LEVEL": "2"}),
]:
    text = p.snapshot(True, extra)
    print("   ", [l for l in text.splitlines() if "homed" in l or "opt-level" in l or "environment" in l][:3])
    alive, frozen = p.both(name, args, extra)
    print("    answer:", alive.stdout.strip()[:40].replace(str(p.base), "<base>") if "run" in args else "")

print("--- a rust-toolchain above the private folder")
(p.base / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "nightly-1999-01-01"\n')
p.snapshot(True)
p.both("unit-graph below a foreign rust-toolchain", ["check", "-Zunstable-options", "--unit-graph", "--offline", "--lib", "--target", p.TARGET])
(p.base / "rust-toolchain.toml").unlink()
print("--- the lockfile: written from the private folder")
(p.proj / "Cargo.lock").unlink()
made = p.cargo(["metadata", "--format-version", "1", "--offline", "--manifest-path", str(p.proj / "Cargo.toml"), "--config", "snapshot.toml"], p.priv)
print("metadata exit", made.returncode, "lockfile beside the manifest:", (p.proj / "Cargo.lock").is_file(), "in the private folder:", (p.priv / "Cargo.lock").exists())
