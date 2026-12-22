import os, signal, subprocess, sys, time, urllib.request, urllib.error, urllib.parse
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from name33 import Names


class Odd:
    NAMES = ["1x", "a.b", "ä", "a b", "std", "self", "a=b", "-lead", "--cfg", "crate", "x" * 200, "Self", "fn", "a-b-c", "_", "a+b", "test", "main"]

    def __init__(self, root, work, port, binary):
        self.root, self.work, self.port, self.binary = Path(root), Path(work).resolve(), port, binary

    def one(self, name, api):
        base = self.work / f"n{self.NAMES.index(name)}-{'api' if api else 'plain'}"
        site = base / "site"
        (site / "src/bin").mkdir(parents=True)
        (site / "Cargo.toml").write_text('[package]\nname = "odd"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n')
        (site / "src/lib.rs").write_text("pub fn nothing() {}\n")
        (site / "rust-toolchain.toml").write_text((self.root / "rust-toolchain.toml").read_text())
        (site / "src/bin" / f"{name}.rs").write_text(Names.BODY.replace("EXTRA", "") + Names.MAIN)
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "RUST_BACKTRACE"))}
        env.update(RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="t", CARGO_TARGET_DIR=str(self.work / "native"))
        done = subprocess.run(["cargo", "run", "-q", "--offline", "--bin", name], cwd=site, env=env, capture_output=True, text=True)
        native = done.stdout.strip() if done.returncode == 0 else "FAILS: " + " / ".join(l for l in done.stderr.strip().splitlines() if l.startswith(("error", "Caused", "  ")))[:170]
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            deadline = time.time() + 120
            while "http://" not in log.read_text() and server.poll() is None and time.time() < deadline:
                time.sleep(0.05)
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/src/bin/{urllib.parse.quote(name)}?x=1", timeout=120) as reply:
                    status, body = reply.status, reply.read().decode()
            except urllib.error.HTTPError as error:
                status, body = error.code, error.read().decode()
            except Exception as error:
                status, body = 0, str(error)
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)
        shown = name if len(name) < 30 else f"x*{len(name)}"
        if native.startswith("FAILS"):
            verdict = "native refuses; here " + ("refused too" if status in (500, 501) else "ANSWERS" if status == 200 else f"status {status}")
        else:
            verdict = "same" if (status, body) == (200, native) else "DIFFERENT"
        leak = " PATH" if api and "/srv/" in body else ""
        print(f"[{'api' if api else 'plain'}] {shown!r}: native {native[:150]!r} | here {status} {body.replace(chr(10), ' | ')[:230]!r} | {verdict}{leak}")


if __name__ == "__main__":
    odd = Odd(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
    for name in Odd.NAMES:
        odd.one(name, False)
    for name in ["a.b", "a b", "-lead", "--cfg", "a=b", "ä"]:
        odd.one(name, True)
