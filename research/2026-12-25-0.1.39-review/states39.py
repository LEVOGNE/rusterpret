import sys, re, os, subprocess, time
from pathlib import Path
src = open(Path(__file__).parent / "native39.py").read()
exec(src[:src.index("# 1. trace")])
OFF = lambda w: f"\n[profile.dev.package.{w}]\noverflow-checks = false\n"
def native_now(base, site, tag):
    env = s.environment(base); env["CARGO_TARGET_DIR"] = str(base / f"native-{tag}")
    done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
    return done.stdout.split() if done.returncode == 0 else ["fails " + done.stderr[-100:]]
for which in ("a", "b"):
    base = work / f"st-{which}"; site = s.lay(base, libs, calls, OFF(which), edges)
    with open(site / "m/Cargo.toml", "a") as f: f.write("\n[features]\nextra = []\nother = []\n")
    manifest = (site / "Cargo.toml").read_text(); amanifest = (site / "a/Cargo.toml").read_text()
    want = native_now(base, site, "one")
    steps = []
    server = s.start(base, site); steps.append(("cold start", s.ask(3), want)); s.stop(server)
    server = s.start(base, site); steps.append(("second start", s.ask(3), want))
    (site / "Cargo.toml").write_text(manifest + "\n# nothing\n"); steps.append(("manifest changed, nothing compiled", s.ask(3), want))
    other = "b" if which == "a" else "a"
    (site / "Cargo.toml").write_text(manifest.replace(OFF(which), OFF(other))); steps.append((f"{other} off instead", s.ask(3), native_now(base, site, "two")))
    (site / "Cargo.toml").write_text(manifest); steps.append(("back", s.ask(3), want))
    (site / "a/Cargo.toml").write_text(amanifest.replace('m = { path = "../m" }', 'm = { path = "../m", features = ["extra"] }')); steps.append(("a turns a feature of m on", s.ask(3), native_now(base, site, "three")))
    (site / "a/Cargo.toml").write_text(amanifest.replace('m = { path = "../m" }', 'm = { path = "../m", features = ["other"] }')); steps.append(("another feature instead", s.ask(3), native_now(base, site, "four")))
    (site / "Cargo.toml").write_text(manifest + "\n[profile.dev]\nopt-level = 1\n"); steps.append(("opt-level 1 for all", s.ask(3), native_now(base, site, "five")))
    (site / "a/Cargo.toml").write_text(amanifest); (site / "Cargo.toml").write_text(manifest); steps.append(("all back", s.ask(3), want))
    s.stop(server)
    seen = [p for p in (base / "cache").rglob("marks-seen")]
    lines = len(seen[0].read_text().splitlines()) if seen else 0
    env = s.environment(base)
    pruned = subprocess.run([binary, "cache", "prune", "--all"], env=env, capture_output=True, text=True)
    server = s.start(base, site); steps.append((f"after cache prune --all ({' '.join((pruned.stdout + pruned.stderr).split())[:60]})", s.ask(3), want)); s.stop(server)
    for label, got, wanted in steps:
        print(f"{which} off first; {label}: {got[0][:150]} {'as cargo run' if got == wanted else 'OTHER, cargo run ' + str(wanted)}", flush=True)
    print(f"   lines in marks-seen before the prune: {lines}")
