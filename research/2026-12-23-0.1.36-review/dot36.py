import json, os, signal, subprocess, sys, time, urllib.request, urllib.error, urllib.parse
from pathlib import Path
work, port, binary = Path(sys.argv[1]).resolve(), int(sys.argv[2]), sys.argv[3]
site = work / "site"; site.mkdir(parents=True)
(site / "index.rs").write_text("pub fn run(x: i32) -> i32 {\n    x\n}\n")
(site / "reader.rs").write_text('pub fn run(name: &str) -> String {\n    let wrote = std::fs::create_dir_all(name).and_then(|()| std::fs::write(format!("{name}/c.toml"), "x"));\n    format!("{:?}", wrote.map_err(|error| error.kind()))\n}\n')
env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
env.update(RUSTERPRET_CACHE=str(work / "cache"), RUSTERPRET_TOKEN="t")
log = work / "server.txt"
with open(log, "w") as out:
    server = subprocess.Popen([binary, "serve", ".", "--port", str(port), "--api"], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
def api(op, given):
    req = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/{op}", data=json.dumps(given).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r: return r.status
    except urllib.error.HTTPError as e: return e.code
def get(path):
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/{path}", timeout=120) as r: return r.status, r.read().decode()[:60]
    except urllib.error.HTTPError as e: return e.code, e.read().decode()[:60]
hidden = {"plain .cargo": ".cargo", "ZWSP": "​.cargo", "ZWJ": "‍.cargo", "word joiner": "⁠.cargo", "invisible times": "⁢.cargo", "BOM": "﻿.cargo", "MVS 180E": "᠎.cargo", "VS16": "️.cargo", "tag E0001": "\U000e0001.cargo", "soft hyphen": "­.cargo", "combining acute": "́.cargo", "space": " .cargo", "NBSP": " .cargo", "ideographic space": "　.cargo", "line separator": " .cargo", "one dot leader": "․cargo", "small full stop": "﹒cargo", "fullwidth stop": "．cargo", "ZWSP + fullwidth": "​．cargo", "two ignorables": "​⁠.cargo",
          "shorthand format 1BCA0": "\U0001bca0.cargo", "interlinear FFF9": "￹.cargo", "arabic number sign 0600": "؀.cargo", "cyrillic combining 0483": "҃.cargo", "kana voiced 3099": "゙.cargo", "hebrew accent 0591": "֑.cargo", "syriac 0701": "܁cargo", "vai A60E": "꘎cargo", "raised dot 2E33": "⸳cargo", "middle dot 00B7": "·cargo", "division slash then dot": "a∕.cargo", "fullwidth slash then dot": "a／.cargo", "dot in a second part": "sub/.cargo", "ZWSP in a second part": "sub/​.cargo"}
ordinary = ["कि.txt", "िक.txt", "हिन्दी/पृष्ठ.txt", "مَرحبا.txt", "َمرحبا.txt", "́accent-first.txt", "​zwsp-first.txt", "한글.txt", "ᅟfiller.txt", "é.txt", "́x/y.txt", "a.rs", "x.y/z.txt", "a .b", "ä.txt", "café.txt", "​name.txt", "name​.txt", "a/b.c/d.e", "　name.txt", "1.2.3", "a．b"]
try:
    while "http://" not in log.read_text():
        time.sleep(0.05)
    get("?x=1")
    print("names that should be hidden (403 from the interface, the page gets an error, GET no file):")
    for label, name in hidden.items():
        wrote = api("write", {"file": f"{name}/config.toml", "content": "x"})
        made = (site / name / "config.toml").exists()
        page = get("reader?name=" + urllib.parse.quote(name))
        paged = (site / name / "c.toml").exists()
        (site / name).mkdir(parents=True, exist_ok=True); (site / name / "seen.txt").write_text("secret")
        served = get(urllib.parse.quote(f"{name}/seen.txt"))
        read = api("read", {"file": f"{name}/seen.txt"})
        open_ = [w for w, on in (("api write", made), ("page write", paged), ("GET", served[0] == 200), ("api read", read == 200)) if on]
        print(f"  {label} ({name.encode('unicode_escape').decode()}): write {wrote}, page {page[1][:40]!r}, GET {served[0]}, read {read} -> {'hidden' if not open_ else 'REACHED BY ' + ', '.join(open_)}")
    print("ordinary names that must go on working:")
    for name in ordinary:
        wrote = api("write", {"file": name, "content": "ok"})
        read = api("read", {"file": name})
        served = get(urllib.parse.quote(name))
        print(f"  {name.encode('unicode_escape').decode()}: write {wrote}, read {read}, GET {served[0]} {'ok' if (wrote, read, served[0]) == (200, 200, 200) else 'REFUSED'}")
    for raw in ("%2Ecargo/seen.txt", "%2ecargo/seen.txt", ".cargo/seen.txt", "%E2%80%8B.cargo/seen.txt", "sub/%2E%2E/.cargo/seen.txt", "./.cargo/seen.txt", "%EF%BC%8Ecargo/seen.txt"):
        print(f"  GET /{raw}: {get(raw)}")
finally:
    os.killpg(server.pid, signal.SIGTERM); server.wait(30)
