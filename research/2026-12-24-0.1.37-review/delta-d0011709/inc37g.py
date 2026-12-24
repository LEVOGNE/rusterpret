import os, sys, subprocess
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
i = Inc(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
for sub in (False, True):
    for spelled in ("SITE/sub/../inner.toml", "SITE/./inner.toml"):
        base, site = i.lay("", {"inner.toml": '[build]\nrustflags = ["--cfg", "probe"]\n', "src/main.rs": 'fn main() {\n    println!("{}", inc::run());\n}\n'})
        if sub:
            (site / "sub").mkdir()
        (base / "home/config.toml").write_text(f'include = ["{spelled.replace("SITE", str(site))}"]\n')
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), CARGO_TARGET_DIR=str(base / "native"))
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
        native = done.stdout.strip() if done.returncode == 0 else "fails: " + done.stderr.strip().splitlines()[-1][:120]
        out = {}
        for api in (False, True):
            armed = {"on": False}
            server, gate, log = i.start(base, site, armed, api=api)
            r = []
            if api:
                i.run_page(r)
            else:
                import urllib.request, urllib.error
                try:
                    with urllib.request.urlopen(f"http://127.0.0.1:{i.port}/", timeout=300) as reply: r.append("200 " + reply.read().decode())
                except urllib.error.HTTPError as e: r.append(f"{e.code} " + e.read().decode())
            i.stop(server, gate)
            out[api] = " ".join(r[0].split())[:200]
        print(f"home includes {spelled}, sub {'exists' if sub else 'missing'}:\n   cargo run: {native}\n   plain: {out[False]}\n   --api: {out[True]}", flush=True)
