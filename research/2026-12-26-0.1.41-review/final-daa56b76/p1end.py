import json, os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
root, work, port = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3])
binaries = [tuple(a.split("=", 1)) for a in sys.argv[4:]]
W = str(work / "witness.so"); LOG = work / "witness.log"
def lay(base, files):
    site = base / "up/site"; site.mkdir(parents=True)
    texts = {"index.rs": 'pub fn run() -> String {\n    format!("{} {}", b::f(), option_env!("SHOWN").unwrap_or("-"))\n}\n',
             "Cargo.toml": '[package]\nname = "p1"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
             "rust-toolchain.toml": (root / "rust-toolchain.toml").read_text(), "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() -> i32 {\n    7\n}\n"}
    for name, text in texts.items():
        (site / name).parent.mkdir(parents=True, exist_ok=True); (site / name).write_text(text)
    (base / "home").mkdir()
    places = {"project": site / ".cargo/config.toml", "home": base / "home/config.toml", "above": base / "up/.cargo/config.toml", "extra": site / ".cargo/extra.toml"}
    for where, text in files.items():
        places[where].parent.mkdir(parents=True, exist_ok=True); places[where].write_text(text)
    return site
def run(binary, base, site, api, options=()):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_"))}
    env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(work / ("cache-" + Path(binary).name)), RUSTERPRET_TOKEN="t")
    log = base / f"server-{time.time_ns()}.txt"
    server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *options, *(["--api"] if api else [])], cwd=site, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
    deadline = time.time() + 240
    while "\nhttp://" not in log.read_text():
        if server.poll() is not None or time.time() > deadline: return "no start: " + log.read_text()[-150:]
        time.sleep(0.05)
    try:
        if api:
            req = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/run", data=json.dumps({"page": "/"}).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
            j = json.loads(urllib.request.urlopen(req, timeout=200).read()); answer = f"{j['status']} {' '.join(j['body'].split())}"
        else:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/", timeout=200) as r: answer = f"200 {r.read().decode()}"
    except urllib.error.HTTPError as e: answer = f"{e.code} {' '.join(e.read().decode().split())}"
    except Exception as e: answer = repr(e)[:80]
    os.killpg(server.pid, signal.SIGTERM); server.wait(30)
    return answer
e = lambda body: {"project": "[env]\n" + body}
CASES = [
    ("LD_PRELOAD plain", e(f'LD_PRELOAD = "{W}"\n')),
    ("LD_PRELOAD forced", e(f'LD_PRELOAD = {{ value = "{W}", force = true }}\n')),
    ("LD_PRELOAD relative", e('LD_PRELOAD = { value = "../../witness.so", relative = true }\n')),
    ("dotted key env.LD_PRELOAD", {"project": f'env.LD_PRELOAD = "{W}"\n'}),
    ("quoted key with an escape", e(f'"LD_PRELOA\\u0044" = "{W}"\n')),
    ("in an included file", {"project": 'include = ["extra.toml"]\n', "extra": f'[env]\nLD_PRELOAD = "{W}"\n'}),
    ("in the folder above", {"above": f'[env]\nLD_PRELOAD = "{W}"\n'}),
    ("in the cargo home", {"home": f'[env]\nLD_PRELOAD = "{W}"\n'}),
    ("LD_LIBRARY_PATH", e('LD_LIBRARY_PATH = "/nonexistent"\n')),
    ("LD_AUDIT", e(f'LD_AUDIT = "{W}"\n')),
    ("DYLD_INSERT_LIBRARIES", e(f'DYLD_INSERT_LIBRARIES = "{W}"\n')),
    ("BASH_FUNC_ulimit%%", e('"BASH_FUNC_ulimit%%" = "() { touch planted; }"\n')),
    ("BASH_ENV, ENV, SHELLOPTS, BASHOPTS, PS4, IFS", e('BASH_ENV = "x"\nENV = "x"\nSHELLOPTS = "xtrace"\nBASHOPTS = "x"\nPS4 = "x"\nIFS = "x"\n')),
    ("ordinary names", e('SHOWN = "shown"\nRUST_LOG = "info"\nENVIRONMENT = "dev"\nENV_NAME = "x"\nMY_LD_PATH = "x"\nld_preload = "x"\nLDFLAGS = "x"\nPATH = "/nonexistent"\nPS1 = "x"\nBASH = "x"\nDYLDX = "x"\nTMPDIR = "/nonexistent-tmp"\n')),
    ("LOCPATH, GLIBC_TUNABLES, CDPATH", e('LOCPATH = "/nonexistent"\nGLIBC_TUNABLES = "glibc.malloc.check=0"\nCDPATH = "/"\nSHOWN = "shown"\n')),
    ("GCONV_PATH", e('GCONV_PATH = "/nonexistent-gconv"\n')),
    ("GETCONF_DIR", e('GETCONF_DIR = "/nonexistent-getconf"\n')),
    ("the five ordinary names", e('SHOWN = "shown"\nENVIRONMENT = "dev"\nENV_NAME = "x"\nLDFLAGS = "x"\nRUST_LOG = "info"\nPS1 = "x"\n')),
]
only = [a for a in sys.argv if a.startswith("only:")]
for slot, (label, files) in enumerate(CASES):
    for tag, binary in binaries:
        for api, options in ((False, ()), (True, ()), (False, ("--analysis-memory", "8192"))):
            if tag != binaries[-1][0] and (api or options): continue
            base = work / f"c{slot}-{tag}-{int(api)}{len(options)}"; site = lay(base, files)
            LOG.unlink(missing_ok=True)
            answer = run(binary, base, site, api, options)
            loaded = sorted({os.path.basename(l) for l in LOG.read_text().splitlines()}) if LOG.exists() else []
            print(f"{label} | {tag}{' --api' if api else ''}{' --analysis-memory' if options else ''}: loaded into {loaded}; planted {(site / 'planted').exists()}; {answer[:210]}", flush=True)
