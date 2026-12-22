import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from name33 import Names

work, port, binary = Path(sys.argv[1]).resolve(), int(sys.argv[2]), sys.argv[3]
HEAD = '[package]\nname = "PKG"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n'
bin_ = lambda name, path="src/twin.rs": f'\n[[bin]]\nname = "{name}"\npath = "{path}"\n'
CASES = {
    "two bins, first written first": (HEAD.replace("PKG", "pack") + bin_("first") + bin_("second"), "first"),
    "two bins, the other order": (HEAD.replace("PKG", "pack") + bin_("second") + bin_("first"), "second"),
    "library and bin share the file": (HEAD.replace("PKG", "pack") + bin_("abin") + '\n[lib]\nname = "thelib"\npath = "src/twin.rs"\n', "thelib"),
    "the package is named like the second bin": (HEAD.replace("PKG", "second") + bin_("first") + bin_("second"), "first"),
    "a comment names the second bin first": (HEAD.replace("PKG", "pack") + '# name = "second"\n' + bin_("first") + bin_("second"), "first"),
    "a description holds name = second": (HEAD.replace("PKG", "pack") + 'description = "name = \\"second\\""\n' + bin_("first") + bin_("second"), "first"),
    "inline tables before the package": ('bin = [{ name = "first", path = "src/twin.rs" }, { name = "second", path = "src/twin.rs" }]\n\n' + HEAD.replace("PKG", "pack"), "first"),
    "an example and a bin of one name share the file": (HEAD.replace("PKG", "pack") + '\n[[example]]\nname = "same"\npath = "src/twin.rs"\n' + bin_("other") + bin_("same"), "other"),
    "a test target named like the second bin stands first": (HEAD.replace("PKG", "pack") + '\n[[test]]\nname = "second"\npath = "examples/e.rs"\n' + bin_("first") + bin_("second"), "first"),
    "single quotes": (HEAD.replace("PKG", "pack") + "\n[[bin]]\nname = 'first'\npath = 'src/twin.rs'\n\n[[bin]]\nname = 'second'\npath = 'src/twin.rs'\n", "first"),
    "path before name": (HEAD.replace("PKG", "pack") + '\n[[bin]]\npath = "src/twin.rs"\nname = "first"\n\n[[bin]]\npath = "src/twin.rs"\nname = "second"\n', "first"),
    "a dependency renamed like the second bin stands first": (HEAD.replace("PKG", "pack") + '\n[dependencies]\nsecond = { path = "mylib", package = "mylib" }\n' + bin_("first") + bin_("second"), "first"),
    "an example named like the second bin stands first": (HEAD.replace("PKG", "pack") + '\n[[example]]\nname = "second"\npath = "examples/e.rs"\n' + bin_("first") + bin_("second"), "first"),
    "dashes": (HEAD.replace("PKG", "pack") + bin_("b-first") + bin_("a-second"), "b_first"),
}
page = Names.BODY.replace("EXTRA", "") + Names.MAIN
wrong = 0
for slot, (label, (manifest, want)) in enumerate(CASES.items()):
    site = work / f"c{slot}/site"
    for name, text in {"Cargo.toml": manifest, "src/twin.rs": page, "src/lib.rs": "pub fn nothing() {}\n", "examples/e.rs": "fn main() {}\n", "mylib/Cargo.toml": '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n', "mylib/src/lib.rs": "pub fn next() {}\n"}.items():
        (site / name).parent.mkdir(parents=True, exist_ok=True)
        (site / name).write_text(text)
    if "thelib" in manifest:
        (site / "src/lib.rs").unlink()
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
    env.update(RUSTERPRET_CACHE=str(work / "cache"), CARGO_TARGET_DIR=str(work / "native"))
    log = site.parent / "server.txt"
    with open(log, "w") as out:
        server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
    try:
        deadline = time.time() + 200
        while "http://" not in log.read_text() and time.time() < deadline and server.poll() is None:
            time.sleep(0.05)
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/src/twin?x=1", timeout=120) as reply:
                got = reply.read().decode()
        except urllib.error.HTTPError as error:
            got = f"{error.code} " + error.read().decode()[:200].replace("\n", " | ")
    finally:
        os.killpg(server.pid, signal.SIGTERM)
        server.wait(30)
    ok = got == f"{want}::inner::Local {want} 1"
    wrong += not ok
    print(f"{label}: {got[:150]!r} | rule says {want} | {'as the rule' if ok else 'NOT AS THE RULE'}")
print("wrong:", wrong)
