import json, os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from any30 import Any
from cargo36 import PAGE, LIB, Cases

root, work, port, binary = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
CONFIG = '[build]\nrustflags = ["--cfg", "one"]\n'
EVIL = '[build]\nrustflags = ["--cfg", "two"]\n'
def lay(name, make):
    p = Any(root, work / name); p.lay()
    Cases.put(p, "index.rs", PAGE); Cases.put(p, "mylib/src/lib.rs", LIB); Cases.put(p, ".cargo/config.toml", CONFIG)
    make(p)
    return p
cases = {
    "a link in the site to .cargo": (lambda p: os.symlink(".cargo", p.site / "alias"), "alias/config.toml"),
    "a link in the site to the site itself": (lambda p: os.symlink(".", p.site / "self"), "self/.cargo/config.toml"),
    "a link to the parent folder": (lambda p: os.symlink("..", p.site / "up"), "up/site/.cargo/config.toml"),
    "a link in a subfolder to ../.cargo": (lambda p: ((p.site / "sub").mkdir(), os.symlink("../.cargo", p.site / "sub/c")), "sub/c/config.toml"),
    "a link to the configuration file itself": (lambda p: os.symlink(".cargo/config.toml", p.site / "conf.toml"), "conf.toml"),
    "no link, the dotted path itself": (lambda p: None, ".cargo/config.toml"),
}
def call(operation, given):
    request = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/{operation}", data=json.dumps(given).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(request, timeout=300) as reply:
            return reply.status, reply.read().decode()
    except urllib.error.HTTPError as error:
        return error.code, error.read().decode()
for slot, (label, (make, target)) in enumerate(cases.items()):
    p = lay(f"a{slot}", make)
    env = p.environment(); env["RUSTERPRET_CACHE"] = str(work / "cache")
    log = p.work / "server.txt"
    with open(log, "w") as out:
        server = subprocess.Popen([binary, "serve", ".", "--port", str(port), "--api"], cwd=p.site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
    try:
        while "\nhttp://" not in log.read_text():
            time.sleep(0.05)
        first = call("run", {"page": "/", "arguments": {"x": 1}})
        body = lambda r: (json.loads(r[1]).get("body", r[1]) if r[0] == 200 else r[1])[:150].replace("\n", " ")
        read = call("read", {"file": target})
        wrote = call("write", {"file": target, "content": EVIL})
        source = 'pub fn run(x: i32) -> String {\n    let wrote = std::fs::write("' + target + '", "[build]\\nrustflags = [\\"--cfg\\", \\"two\\"]\\n");\n    let read = std::fs::read_to_string("' + target + '").map(|text| text.len());\n    format!("{wrote:?} {read:?} {x}")\n}\n'
        (p.site / "writer.rs").write_text(source)
        paged = call("run", {"page": "/writer", "arguments": {"x": 1}})
        print(f"   a page writes and reads {target}: {body(paged)}")
        after = call("run", {"page": "/", "arguments": {"x": 1}})
        changed = (p.site / ".cargo/config.toml").read_text() != CONFIG
        print(f"{label}\n   first run: {body(first)}\n   read {target}: {read[0]} {read[1][:110]}\n   write: {wrote[0]} {wrote[1][:140]}\n   the configuration on disk changed: {changed}\n   run after: {body(after)}".replace(str(p.work), "W"))
    finally:
        os.killpg(server.pid, signal.SIGTERM); server.wait(30)
