import os, sys, subprocess, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
i = Inc(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
def run(label, config, files, home=None):
    base, site = i.lay(config, dict(files, **{"src/main.rs": 'fn main() {\n    println!("{}", inc::run());\n}\n'}))
    far = base / "far/deep"; far.mkdir(parents=True)
    (base / "far/a.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n')
    (base / "far/inner.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n')
    os.symlink(far, site / ".cargo/lnk"); os.symlink(far, site / "lnk")
    if home: (base / "home/config.toml").write_text(home.replace("SITE", str(site)))
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
    env.update(CARGO_HOME=str(base / "home"), CARGO_TARGET_DIR=str(base / "native"))
    done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
    native = done.stdout.strip() if done.returncode == 0 else "fails: " + done.stderr.strip().splitlines()[-1][:120]
    out = []
    for api in (False, True):
        server, gate, log = i.start(base, site, {"on": False}, api=api)
        r = []
        if api: i.run_page(r)
        else:
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{i.port}/", timeout=300) as reply: r.append("200 " + reply.read().decode())
            except urllib.error.HTTPError as e: r.append(f"{e.code} " + e.read().decode())
        i.stop(server, gate); out.append(" ".join(r[0].split())[:200])
    print(f"{label}\n   cargo run: {native}\n   plain: {out[0]}\n   --api: {out[1]}", flush=True)
inner = {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n', "inner.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}
run("project includes lnk/../a.toml (lnk -> far/deep, far/a.toml sets probe)", 'include = ["lnk/../a.toml"]\n', inner)
run("home includes SITE/lnk/../inner.toml", "", inner, 'include = ["SITE/lnk/../inner.toml"]\n')
run("project includes lnk/../../a.toml (lexically outside .cargo, inside the site)", 'include = ["lnk/../../inner.toml"]\n', inner)
