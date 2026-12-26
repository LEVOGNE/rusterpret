import os, signal, subprocess, sys, time, urllib.request, urllib.error, json
from pathlib import Path
work, port = Path(sys.argv[1]).resolve(), int(sys.argv[2])
binaries = [tuple(a.split("=", 1)) for a in sys.argv[3:]]
PAGE = '''use std::io::Write;

fn deep(n: u64) -> u64 {
    1 + deep(n + 1)
}

fn wide(n: u64) -> u64 {
    let block = [n; 4096];
    block[(n % 4096) as usize] + wide(n + 1)
}

struct Endless;

impl std::fmt::Display for Endless {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        loop {
            std::hint::black_box(0);
        }
    }
}

pub fn run(n: i32) -> String {
    print!("buf-{n}-");
    match n {
        0 => loop {
            std::hint::black_box(0);
        },
        1 => deep(0).to_string(),
        2 => {
            let mut kept = Vec::new();
            loop {
                kept.push(vec![1u8; 1 << 20]);
            }
        }
        3 => std::thread::spawn(|| 1).join().map_or(String::new(), |v| v.to_string()),
        4 => std::fs::read_to_string("/etc/hostname").unwrap_or_default(),
        5 => {
            std::thread::sleep(std::time::Duration::from_secs(600));
            String::from("slept")
        }
        6 => wide(0).to_string(),
        7 => String::from("normal"),
        8 => panic!("a panic of the page"),
        9 => {
            std::mem::forget(std::io::stdout().lock());
            loop {
                std::hint::black_box(0);
            }
        }
        10 => {
            println!("{}", Endless);
            String::new()
        }
        11 => {
            let _ = std::io::stderr().write_all(b"err-direct");
            eprint!("err-11-");
            loop {
                std::hint::black_box(0);
            }
        }
        12 => {
            std::panic::set_hook(Box::new(|_| {
                let _ = std::fs::write("hook-ran.txt", "x");
            }));
            println!("{}", Endless);
            String::new()
        }
        _ => String::new(),
    }
}
'''
ALLOC = '''use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicI32, Ordering};

static MODE: AtomicI32 = AtomicI32::new(0);

struct Own;

unsafe impl GlobalAlloc for Own {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        match MODE.swap(0, Ordering::Relaxed) {
            1 => {
                let _ = std::fs::write("dealloc-wrote.txt", "written in the closing");
            }
            2 => {
                print!("printed-in-dealloc");
            }
            3 => panic!("a panic in dealloc"),
            _ => {}
        }
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static OWN: Own = Own;

pub fn run(n: i32) -> String {
    print!("alloc-buf-{n}-");
    if n == 0 {
        return String::from("normal");
    }
    MODE.store(n, Ordering::Relaxed);
    loop {
        std::hint::black_box(0);
    }
}
'''
def ask(port, path, api=False):
    started = time.time()
    try:
        if api:
            req = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/run", data=json.dumps(path).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
            with urllib.request.urlopen(req, timeout=120) as reply: return ("api", " ".join(reply.read().decode().split())), time.time() - started
        with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=120) as reply:
            return (reply.status, reply.headers.get("X-Rusterpret-Steps"), reply.read().decode()), time.time() - started
    except urllib.error.HTTPError as error:
        import re
        return (error.code, error.headers.get("X-Rusterpret-Steps"), error.headers.get("X-Rusterpret-Error-Kind"), re.sub(r"thread '[^']*' \\(\\d+\\)", "thread", " ".join(error.read().decode().split()))[:400]), time.time() - started
    except Exception as error:
        return ("no answer", repr(error)[:80]), time.time() - started
results = {}
for tag, binary in binaries:
    for api in (False, True):
        base = work / f"{tag}-{'api' if api else 'plain'}"; site = base / "site"; site.mkdir(parents=True)
        (site / "index.rs").write_text(PAGE); (site / "alloc.rs").write_text(ALLOC); (site / "other.rs").write_text("pub fn run() -> i32 {\n    println!(\"other-printed\");\n    41 + 1\n}\n")
        env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
        env.update(RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t")
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None: raise SystemExit(log.read_text())
            time.sleep(0.05)
        rows = []
        plan = [("/?n=%d" % n) for n in range(13)]
        for path in plan + ["/alloc?n=0", "/alloc?n=1", "/alloc?n=2", "/alloc?n=3", "/alloc?n=0"]:
            if api:
                page, n = path.split("?n="); got, took = ask(port, {"page": page, "arguments": {"n": int(n)}}, True)
            else:
                got, took = ask(port, path)
            after, _ = ask(port, "/?n=7") if not api else (None, 0)
            other, _ = ask(port, "/other") if not api else (None, 0)
            time.sleep(0.2)
            text = log.read_text()
            n = path.split("=")[1]; mark = ("alloc-buf-" if "alloc" in path else "buf-") + n + "-"
            rows.append((path, got, round(took, 1), mark in text, after, other))
        os.killpg(server.pid, signal.SIGTERM); server.wait(30)
        text = log.read_text()
        extra = {k: (k in text) for k in ("printed-in-dealloc", "a panic in dealloc", "err-11-", "err-direct", "already borrowed", "BorrowMutError")}
        files = sorted(p.name for p in site.iterdir() if p.suffix == ".txt")
        results[(tag, api)] = (rows, extra, files, str(base) in " ".join(str(r[1]) for r in rows))
tags = [t for t, _ in binaries]
for api in (False, True):
    print(f"== {'behind --api' if api else 'plain'}")
    new = results[(tags[-1], api)]; old = results[(tags[0], api)]
    for (path, got, took, logged, after, other), (_, ogot, otook, ologged, oafter, oother) in zip(new[0], old[0]):
        same = got == ogot
        print(f"{path}: {str(got)[:150]} | answer {'as ' + tags[0] if same else 'OTHER THAN ' + tags[0] + ': ' + str(ogot)[:150]} | {took} s (before {otook}) | buffer logged {logged} (before {ologged})" + ("" if api else f" | next request {after[2] if after and after[0] == 200 else after} | other page {other[2] if other and other[0] == 200 else other}"))
    print(f"   in the log: {new[1]} (before {old[1]}); files made {new[2]} (before {old[2]}); real path in an answer {new[3]}")
