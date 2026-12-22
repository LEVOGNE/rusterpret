import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path

work, port = Path(sys.argv[1]).resolve(), int(sys.argv[2])
binaries = [pair.split("=", 1) for pair in sys.argv[3:]]
bad = b"n\xff\xfe"
page = "pub fn run(x: i32) -> i32 {\n    x + 1\n}\n"
for tag, binary in binaries:
    base = work / tag
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
    env["RUSTERPRET_TOKEN"] = "t"
    (base / "plain").mkdir(parents=True)
    (base / "plain/index.rs").write_text(page)
    for args in ([b"serve", bad], [b"serve", b".", b"--port", bad], [bad], [b"mcp", bad], [b"--worker", bad], [b"serve", b".", bad]):
        child = subprocess.Popen([binary.encode(), *args], cwd=base / "plain", env={**env, "RUSTERPRET_CACHE": str(base / "cache")}, stdout=subprocess.PIPE, stderr=subprocess.PIPE, stdin=subprocess.DEVNULL, start_new_session=True)
        try:
            _, said = child.communicate(timeout=25)
            print(f"{tag} | args {args}: exit {child.returncode}; {said.decode(errors='replace').strip().splitlines()[-1][:170] if said.strip() else ''!r}")
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            _, said = child.communicate()
            print(f"{tag} | args {args}: still running after 25 s (it took the call without the argument); output: {said.decode(errors='replace').strip().splitlines()[-1:]}")
    cases = {
        "cache folder not UTF-8": (base / "plain", os.fsencode(base) + b"/cache-" + bad, []),
        "cache folder not UTF-8, --api": (base / "plain", os.fsencode(base) + b"/cacheapi-" + bad, ["--api"]),
        "served folder not UTF-8": (None, os.fsencode(base) + b"/cache", []),
        "served folder not UTF-8, --api": (None, os.fsencode(base) + b"/cache", ["--api"]),
    }
    for label, (site, cache, options) in cases.items():
        if site is None:
            site = os.fsencode(base) + b"/site-" + bad + (b"-api" if options else b"")
            os.makedirs(site, exist_ok=True)
            with open(site + b"/index.rs", "w") as file:
                file.write(page)
        log = base / f"log-{len(os.listdir(base))}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port), "--analysis-limit", "20", *options], cwd=site, stdout=out, stderr=subprocess.STDOUT, env={**{os.fsencode(k): os.fsencode(v) for k, v in env.items()}, b"RUSTERPRET_CACHE": cache}, start_new_session=True)
        try:
            deadline = time.time() + 240
            while b"http://" not in log.read_bytes() and server.poll() is None and time.time() < deadline:
                time.sleep(0.05)
            if server.poll() is not None:
                print(f"{tag} | {label}: the server ended with {server.returncode}: {log.read_text(errors='replace').strip().splitlines()[-1][:200]!r}")
                continue
            begun = time.time()
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{port}/?x=1", timeout=120) as reply:
                    got = (reply.status, reply.read().decode())
            except urllib.error.HTTPError as error:
                got = (error.code, error.read().decode(errors="replace")[:260])
            lines = [l[:200] for l in log.read_text(errors="replace").splitlines() if l.startswith("rusterpret:")]
            print(f"{tag} | {label}: {got} in {round(time.time() - begun, 1)} s; output: {lines[-2:]}")
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)
