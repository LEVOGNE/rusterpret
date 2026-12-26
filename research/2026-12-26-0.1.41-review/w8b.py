import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
root, work, port, binary = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
HEAD = '''use std::io::{Read, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd, AsRawFd};

unsafe extern "C" {
    fn close(fd: i32) -> i32;
    fn dup(fd: i32) -> i32;
    fn dup2(from: i32, to: i32) -> i32;
    fn fcntl(fd: i32, command: i32, argument: i32) -> i32;
    fn isatty(fd: i32) -> i32;
    fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
    fn fsync(fd: i32) -> i32;
    fn write(fd: i32, bytes: *const u8, count: usize) -> isize;
    fn read(fd: i32, bytes: *mut u8, count: usize) -> isize;
}

fn e() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

fn c(fd: i32) -> String {
    let r = unsafe { close(fd) };
    format!("{r}/{}", if r < 0 { e() } else { 0 })
}

fn r<T: std::fmt::Display + PartialOrd + Default>(value: T) -> String {
    match value < T::default() {
        true => format!("{value}/{}", e()),
        false => format!("{value}"),
    }
}
'''
CASES = [
    ("close 1 twice", 'format!("{} {}", c(1), c(1))'),
    ("close 2 twice, close 0 twice", 'format!("{} {} {} {}", c(2), c(2), c(0), c(0))'),
    ("write to closed 1", '{ c(1); r(unsafe { write(1, b"x".as_ptr(), 1) }) }'),
    ("write of nothing to closed 1", '{ c(1); r(unsafe { write(1, b"x".as_ptr(), 0) }) }'),
    ("write to closed 2", '{ c(2); r(unsafe { write(2, b"x".as_ptr(), 1) }) }'),
    ("println and flush after close", '{ println!("a"); c(1); println!("b"); format!("{:?}", std::io::stdout().flush().map_err(|e| e.raw_os_error())) }'),
    ("eprintln after close of 2", '{ c(2); eprintln!("b"); String::from("done") }'),
    ("read from closed 0", '{ c(0); let mut b = [0u8; 4]; r(unsafe { read(0, b.as_mut_ptr(), 4) }) }'),
    ("stdin read_to_string after close of 0", '{ c(0); let mut s = String::new(); format!("{:?}", std::io::stdin().read_to_string(&mut s).map_err(|e| e.raw_os_error())) }'),
    ("metadata of closed 1", '{ c(1); let f = unsafe { std::fs::File::from_raw_fd(1) }; let m = f.metadata().map(|_| 0).map_err(|e| e.raw_os_error()); let _ = f.into_raw_fd(); format!("{m:?}") }'),
    ("dup of closed 1", '{ c(1); r(unsafe { dup(1) }) }'),
    ("dup of 2 after close of 1", '{ c(1); r(unsafe { dup(2) }) }'),
    ("dup2 of 2 onto closed 1", '{ c(1); r(unsafe { dup2(2, 1) }) }'),
    ("dup2 of 2 onto closed 1, then write to 1", '{ c(1); unsafe { dup2(2, 1) }; r(unsafe { write(1, b"x".as_ptr(), 1) }) }'),
    ("dup2 of closed 1 onto 5", '{ c(1); r(unsafe { dup2(1, 5) }) }'),
    ("fcntl F_GETFD on closed 1", '{ c(1); r(unsafe { fcntl(1, 1, 0) }) }'),
    ("fcntl F_GETFL on closed 1", '{ c(1); r(unsafe { fcntl(1, 3, 0) }) }'),
    ("fcntl F_DUPFD from 2 with lowest 3 after close of 1", '{ c(1); let n = unsafe { fcntl(2, 0, 3) }; format!("{}", n >= 3) }'),
    ("fcntl F_DUPFD from 2 with lowest 0 after close of 1", '{ c(1); r(unsafe { fcntl(2, 0, 0) }) }'),
    ("fcntl F_DUPFD from 2 with lowest 2 after close of 1", '{ c(1); let n = unsafe { fcntl(2, 0, 2) }; format!("{}", n >= 3) }'),
    ("fcntl F_DUPFD from 1 with lowest 2 after close of 2", '{ c(2); r(unsafe { fcntl(1, 0, 2) }) }'),
    ("isatty of closed 1", '{ c(1); format!("{} {}", unsafe { isatty(1) }, e()) }'),
    ("lseek on closed 1", '{ c(1); r(unsafe { lseek(1, 0, 1) }) }'),
    ("fsync on closed 1", '{ c(1); r(unsafe { fsync(1) }) }'),
    ("create a file after close of 1", '{ c(1); let f = std::fs::File::create("w8-made.txt").map(|f| f.as_raw_fd()).map_err(|e| e.raw_os_error()); format!("{f:?}") }'),
    ("open a file after close of 0", '{ c(0); let f = std::fs::File::open("index.rs").map(|f| f.as_raw_fd()).map_err(|e| e.raw_os_error()); format!("{f:?}") }'),
    ("open a file after close of 2", '{ c(2); let f = std::fs::File::open("index.rs").map(|f| f.as_raw_fd()).map_err(|e| e.raw_os_error()); format!("{f:?}") }'),
    ("read_to_string after close of 1", '{ c(1); format!("{:?}", std::fs::read_to_string("index.rs").map(|t| t.len() > 10).map_err(|e| e.raw_os_error())) }'),
    ("fs::write after close of 1", '{ c(1); format!("{:?}", std::fs::write("w8-written.txt", "x").map_err(|e| e.raw_os_error())) }'),
    ("metadata by path after close of 1", '{ c(1); format!("{:?}", std::fs::metadata("index.rs").map(|m| m.is_file()).map_err(|e| e.raw_os_error())) }'),
    ("read_dir after close of 1", '{ c(1); format!("{:?}", std::fs::read_dir(".").map(|d| d.count() > 0).map_err(|e| e.raw_os_error())) }'),
    ("read_dir after close of 1, then println", '{ c(1); let d = std::fs::read_dir(".").map(|d| d.count() > 0).map_err(|e| e.raw_os_error()); println!("to the listing?"); format!("{d:?}") }'),
    ("try_clone of stdout after its close", '{ c(1); format!("{:?}", std::io::stdout().as_fd().try_clone_to_owned().map(|f| f.as_raw_fd() >= 3).map_err(|e| e.raw_os_error())) }'),
    ("try_clone of stderr after close of 1", '{ c(1); format!("{:?}", std::io::stderr().as_fd().try_clone_to_owned().map(|f| f.as_raw_fd() >= 3).map_err(|e| e.raw_os_error())) }'),
    ("try_clone of stdout while open", '{ format!("{:?}", std::io::stdout().as_fd().try_clone_to_owned().map(|f| f.as_raw_fd() >= 3).map_err(|e| e.raw_os_error())) }'),
    ("open then close 1 then open again", '{ let a = std::fs::File::open("index.rs").unwrap(); c(1); let b = std::fs::File::open("index.rs").map(|f| f.as_raw_fd()).map_err(|e| e.raw_os_error()); format!("{} {b:?}", a.as_raw_fd() >= 3) }'),
    ("close a file, close 1, open: which number", '{ let a = std::fs::File::open("index.rs").unwrap(); let n = a.as_raw_fd(); drop(a); c(1); let b = std::fs::File::open("index.rs").map(|f| f.as_raw_fd() == n).map_err(|e| e.raw_os_error()); format!("{b:?}") }'),
    ("close of a number never opened", 'c(77)'),
    ("close of -1", 'c(-1)'),
    ("write to 0 while open", 'format!("{}", unsafe { write(0, b"x".as_ptr(), 0) } )'),
    ("/dev/fd/1 after close of 1", '{ c(1); format!("{:?}", std::fs::File::open("/dev/fd/1").map(|_| 0).map_err(|e| e.raw_os_error())) }'),
    ("TcpListener after close of 1", '{ c(1); format!("{:?}", std::net::TcpListener::bind("127.0.0.1:0").map(|l| l.as_raw_fd()).map_err(|e| e.raw_os_error())) }'),
    ("panic after close of 2", '{ c(2); let v: Vec<u8> = Vec::new(); format!("{}", v[std::hint::black_box(3)]) }'),
    ("close 1, dup2 2 onto 1, close 1 again, close 1 again", '{ c(1); unsafe { dup2(2, 1) }; format!("{} {}", c(1), c(1)) }'),
    ("ordinary: lock stderr and write", '{ let mut e = std::io::stderr().lock(); let r = writeln!(e, "x"); format!("{r:?}") }'),
    ("ordinary: boxed stdout and stderr as dyn Write", '{ let mut sinks: Vec<Box<dyn Write>> = vec![Box::new(std::io::stdout()), Box::new(std::io::stderr())]; let r: Vec<bool> = sinks.iter_mut().map(|s| writeln!(s, "x").is_ok()).collect(); format!("{r:?}") }'),
    ("ordinary: is_terminal of the three", '{ use std::io::IsTerminal; format!("{} {} {}", std::io::stdin().is_terminal(), std::io::stdout().is_terminal(), std::io::stderr().is_terminal()) }'),
    ("ordinary: raw numbers of the three", 'format!("{} {} {}", std::io::stdin().as_raw_fd(), std::io::stdout().as_raw_fd(), std::io::stderr().as_raw_fd())'),
    ("ordinary: LineWriter around stdout lock, flush", '{ let mut w = std::io::LineWriter::new(std::io::stdout().lock()); let a = write!(w, "x"); let b = w.flush(); format!("{a:?} {b:?}") }'),
    ("ordinary: BufWriter around stderr, flush", '{ let mut w = std::io::BufWriter::new(std::io::stderr()); let a = write!(w, "x"); let b = w.flush(); format!("{a:?} {b:?}") }'),
    ("fcntl F_SETFD on closed 2", '{ c(2); r(unsafe { fcntl(2, 2, 1) }) }'),
    ("fcntl F_GETFD on open 1", 'r(unsafe { fcntl(1, 1, 0) })'),
    ("isatty of open 1", 'format!("{}", unsafe { isatty(1) })'),
    ("write to 0 with a byte", 'format!("{}", unsafe { write(0, b"x".as_ptr(), 1) } >= 0)'),
]
arms = "".join(f"        {n} => {body},\n" for n, (_, body) in enumerate(CASES))
page = HEAD + "\npub fn run(n: i32) -> String {\n    match n {\n" + arms + "        _ => String::new(),\n    }\n}\n"
site = work / "site"; site.mkdir(parents=True)
(site / "index.rs").write_text(page)
(work / "main.rs").write_text('#[path = "site/index.rs"]\nmod page;\n\nfn main() {\n    let mut args = std::env::args().skip(1);\n    let n: i32 = args.next().unwrap().parse().unwrap();\n    let out = args.next().unwrap();\n    let text = page::run(n);\n    std::fs::write(out, text).unwrap();\n}\n')
toolchain = [l.split('"')[1] for l in (root / "rust-toolchain.toml").read_text().splitlines() if "channel" in l][0]
done = subprocess.run(["rustc", f"+{toolchain}", "--edition", "2024", "-A", "warnings", "-o", str(work / "native"), str(work / "main.rs")], capture_output=True, text=True)
if done.returncode: raise SystemExit(done.stderr[-1500:])
env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
env["RUSTERPRET_CACHE"] = str(work / "cache")
log = work / "server.txt"
with open(log, "w") as out:
    server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
while "\nhttp://" not in log.read_text():
    if server.poll() is not None: raise SystemExit(log.read_text())
    time.sleep(0.05)
tally = {"same": 0, "refused": 0, "third": 0}
try:
    for n, (label, _) in enumerate(CASES):
        result = work / f"native-{n}.txt"
        ran = subprocess.run([str(work / "native"), str(n), str(result)], cwd=site, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=20)
        native = result.read_text() if result.exists() else f"exit {ran.returncode} {'panicked' if 'panicked' in ran.stderr else ran.stderr[-60:]}"
        for junk in ("w8-made.txt", "w8-written.txt"):
            (site / junk).unlink(missing_ok=True)
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/?n={n}", timeout=60) as reply: served = reply.read().decode()
        except urllib.error.HTTPError as error:
            body = " ".join(error.read().decode().split())
            served = f"{error.code}: " + (body.split("Not supported yet: ")[1][:150] if "Not supported yet: " in body else body[:150])
        except Exception as error:
            served = f"no answer: {error!r}"[:120]
        for junk in ("w8-made.txt", "w8-written.txt"):
            (site / junk).unlink(missing_ok=True)
        kind = "same" if served == native else ("refused" if served.startswith("501") else ("same" if served.startswith("500") and "panicked" in served and "exit 101" in native else "third"))
        tally[kind] += 1
        print(f"{kind.upper():7} {label}: native `{native}`, served `{served}`", flush=True)
finally:
    os.killpg(server.pid, signal.SIGTERM); server.wait(30)
print(tally)
