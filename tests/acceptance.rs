#![feature(f16, f128)]

use std::fs;
use std::hint::black_box;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::panic;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[path = "../examples/calculator.rs"]
mod calculator;

#[path = "programs/doubled.rs"]
mod doubled;

#[path = "programs/fib.rs"]
mod fib;

#[path = "programs/tripled.rs"]
mod tripled;

#[allow(clippy::all)]
#[path = "programs/scope.rs"]
mod scope;

#[allow(clippy::all)]
#[path = "programs/extras.rs"]
mod extras;

#[allow(clippy::all)]
#[path = "programs/page.rs"]
mod page;

#[path = "programs/pair.rs"]
mod pair;

#[allow(clippy::all)]
#[path = "programs/pair_flag.rs"]
mod pair_flag;

#[allow(clippy::all)]
#[path = "programs/pair_overflow.rs"]
mod pair_overflow;

#[allow(clippy::all)]
#[path = "programs/pair_shapes.rs"]
mod pair_shapes;

#[allow(clippy::all)]
#[path = "programs/numbers.rs"]
mod numbers;

#[allow(clippy::all)]
#[path = "programs/shapes.rs"]
mod shapes;

#[allow(clippy::all)]
#[path = "programs/collections.rs"]
mod collections;

#[allow(clippy::all)]
#[path = "programs/abstractions.rs"]
mod abstractions;

#[allow(clippy::all)]
#[path = "programs/system.rs"]
mod system;

#[allow(clippy::all)]
#[path = "programs/waiting.rs"]
mod waiting;

#[allow(clippy::all)]
#[path = "programs/math.rs"]
mod math;

#[allow(clippy::all)]
#[path = "programs/clock.rs"]
mod clock;

#[allow(clippy::all)]
#[path = "programs/details.rs"]
mod details;

#[allow(clippy::all)]
#[path = "programs/integers.rs"]
mod integers;

#[allow(clippy::all)]
#[path = "programs/exotic.rs"]
mod exotic;

#[allow(clippy::all)]
#[path = "programs/arithmetic.rs"]
mod arithmetic;

#[allow(clippy::all)]
#[path = "programs/unwinding.rs"]
mod unwinding;

#[path = "../examples/vorgaenge/vorgaenge.rs"]
mod vorgaenge;

struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
    bytes: Vec<u8>,
}

impl Reply {
    fn parse(bytes: &[u8]) -> Reply {
        let split = bytes
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .map_or(bytes.len(), |index| index + 4);
        let head = String::from_utf8_lossy(&bytes[..split]);
        let body = bytes[split..].to_vec();
        let mut lines = head.trim_end().split("\r\n");
        let status = lines
            .next()
            .and_then(|line| line.split(' ').nth(1))
            .and_then(|code| code.parse().ok());
        let headers = lines
            .filter_map(|line| line.split_once(": "))
            .map(|(name, value)| (name.to_ascii_lowercase(), value.to_owned()))
            .collect();
        Reply {
            status: status.unwrap_or(0),
            headers,
            body: String::from_utf8_lossy(&body).into_owned(),
            bytes: body,
        }
    }

    fn header(&self, name: &str) -> &str {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    }
}

struct Random(u64);

impl Random {
    fn seeded() -> Random {
        Random(Self::setting("RUSTERPRET_SEED", 20_261_128))
    }

    fn rounds() -> u64 {
        Self::setting("RUSTERPRET_ROUNDS", 300)
    }

    fn setting(name: &str, fallback: u64) -> u64 {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(fallback)
    }

    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 16
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn number(&mut self) -> i32 {
        match self.below(4) {
            0 => self.below(41) as i32 - 20,
            1 => self.below(2_001) as i32 - 1_000,
            _ => self.next() as u32 as i32,
        }
    }

    fn bytes(&mut self, alphabet: &[u8], most: u64) -> Vec<u8> {
        let length = self.below(most + 1);
        (0..length)
            .map(|_| alphabet[self.below(alphabet.len() as u64) as usize])
            .collect()
    }
}

struct Held {
    page: String,
    stream: TcpStream,
}

impl Held {
    fn answer(mut self, word: &str) {
        writeln!(self.stream, "{word}").expect("answer of the gate");
    }

    fn release(self) {
        self.answer("go");
    }
}

struct Gate {
    address: String,
    held: Mutex<Receiver<Held>>,
}

impl Gate {
    const PATIENCE: Duration = Duration::from_secs(60);

    fn open() -> Gate {
        let listener = TcpListener::bind("127.0.0.1:0").expect("gate");
        let address = listener.local_addr().expect("gate address").to_string();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut line = String::new();
                let mut reader = BufReader::new(stream.try_clone().expect("gate stream"));
                reader.read_line(&mut line).expect("announcement");
                let page = line.trim().trim_start_matches("analysis ").to_owned();
                if sender.send(Held { page, stream }).is_err() {
                    break;
                }
            }
        });
        Gate {
            address,
            held: Mutex::new(receiver),
        }
    }

    fn any(&self) -> Held {
        self.held
            .lock()
            .expect("gate")
            .recv_timeout(Self::PATIENCE)
            .expect("an analysis must reach the gate")
    }

    fn next(&self, page: &str) -> Held {
        let held = self.any();
        assert_eq!(held.page, page);
        held
    }
}

struct Live {
    child: Child,
    address: String,
    directory: PathBuf,
    file: PathBuf,
    log: Mutex<Receiver<String>>,
}

impl Live {
    const BINARY: &'static str = env!("CARGO_BIN_EXE_rusterpret");
    const PROGRAM: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs");
    const EXAMPLE: &'static str = include_str!("../examples/calculator.rs");
    const DOUBLED: &'static str = include_str!("programs/doubled.rs");
    const TRIPLED: &'static str = include_str!("programs/tripled.rs");
    const SCOPE: &'static str = include_str!("programs/scope.rs");
    const FIB: &'static str = include_str!("programs/fib.rs");
    const EXTRAS: &'static str = include_str!("programs/extras.rs");
    const PAGE: &'static str = include_str!("programs/page.rs");
    const PAIR: &'static str = include_str!("programs/pair.rs");
    const PAIR_FLAG: &'static str = include_str!("programs/pair_flag.rs");
    const PAIR_OVERFLOW: &'static str = include_str!("programs/pair_overflow.rs");
    const PAIR_SHAPES: &'static str = include_str!("programs/pair_shapes.rs");
    const NUMBERS: &'static str = include_str!("programs/numbers.rs");
    const SHAPES: &'static str = include_str!("programs/shapes.rs");
    const COLLECTIONS: &'static str = include_str!("programs/collections.rs");
    const ABSTRACTIONS: &'static str = include_str!("programs/abstractions.rs");
    const SYSTEM: &'static str = include_str!("programs/system.rs");
    const WAITING: &'static str = include_str!("programs/waiting.rs");
    const MATH: &'static str = include_str!("programs/math.rs");
    const CLOCK: &'static str = include_str!("programs/clock.rs");
    const DETAILS: &'static str = include_str!("programs/details.rs");
    const INTEGERS: &'static str = include_str!("programs/integers.rs");
    const EXOTIC: &'static str = include_str!("programs/exotic.rs");
    const UNWINDING: &'static str = include_str!("programs/unwinding.rs");
    const HOOK: &'static str = include_str!("programs/hook.rs");
    const RECORDS_PAGE: &'static str = include_str!("../examples/vorgaenge/vorgaenge.rs");
    const RECORDS: &'static str = include_str!("../examples/vorgaenge/records.rs");
    const ARITHMETIC: &'static str = include_str!("programs/arithmetic.rs");
    const HTML: &'static str = "text/html; charset=utf-8";
    const CACHE: &'static str = concat!(env!("CARGO_TARGET_TMPDIR"), "/cache");

    fn start(name: &str, source: &str) -> Live {
        let directory = Self::directory(name);
        let file = directory.join("live.rs");
        fs::write(&file, source).expect("source file");
        let mut command = Self::server();
        command.arg("serve").arg(&file).args(["--port", "0"]);
        Self::launch(command, directory, file)
    }

    fn folder(name: &str, files: &[(&str, &str)]) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Self::server();
        command.current_dir(&site).args(["--port", "0"]);
        Self::launch(command, directory, site.join("index.rs"))
    }

    fn gated(name: &str, files: &[(&str, &str)], gate: &Gate) -> Live {
        Self::behind(name, files, gate, &["--port", "0"])
    }

    fn limited(name: &str, files: &[(&str, &str)], gate: &Gate, seconds: u64) -> Live {
        let seconds = seconds.to_string();
        Self::behind(
            name,
            files,
            gate,
            &["--analysis-limit", &seconds, "--port", "0"],
        )
    }

    fn behind(name: &str, files: &[(&str, &str)], gate: &Gate, options: &[&str]) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Self::server();
        command
            .current_dir(&site)
            .args(options)
            .env("RUSTERPRET_GATE", &gate.address);
        Self::launch(command, directory, site.join("index.rs"))
    }

    fn analysers(&self) -> Vec<String> {
        let listed = Command::new("pgrep")
            .args(["-P", &self.child.id().to_string()])
            .output()
            .expect("pgrep must run");
        String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn directory(name: &str) -> PathBuf {
        let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("rusterpret-{}-{name}", std::process::id()));
        fs::create_dir_all(&directory).expect("temporary directory");
        directory
    }

    fn put(path: &std::path::Path, content: &[u8]) {
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, content).expect("file");
    }

    fn site(&self, path: &str) -> PathBuf {
        self.directory.join("site").join(path)
    }

    fn launch(mut command: Command, directory: PathBuf, file: PathBuf) -> Live {
        command.env("RUSTERPRET_TETHER", "1");
        Self::attach(command, directory, file)
    }

    fn loose(name: &str, source: &str) -> Live {
        let directory = Self::directory(name);
        let file = directory.join("live.rs");
        fs::write(&file, source).expect("source file");
        let mut command = Self::server();
        command.arg("serve").arg(&file).args(["--port", "0"]);
        Self::attach(command, directory, file)
    }

    fn server() -> Command {
        match std::env::var_os("RUSTERPRET_BINARY") {
            Some(other) => Command::new(other),
            None => {
                let changed = |path: &str| fs::metadata(path).and_then(|data| data.modified()).ok();
                assert!(
                    changed(Self::BINARY) >= changed(Self::PROGRAM),
                    "the rusterpret binary is older than src/main.rs: cargo did not rebuild it"
                );
                Command::new(Self::BINARY)
            }
        }
    }

    fn kept(name: &str, source: &str, cache: &std::path::Path) -> Live {
        let directory = Self::directory(name);
        let file = directory.join("live.rs");
        fs::write(&file, source).expect("source file");
        let mut command = Self::server();
        command.arg("serve").arg(&file).args(["--port", "0"]);
        command.env("RUSTERPRET_CACHE", cache);
        Self::launch(command, directory, file)
    }

    fn attach(mut command: Command, directory: PathBuf, file: PathBuf) -> Live {
        if !command
            .get_envs()
            .any(|(name, _)| name == "RUSTERPRET_CACHE")
        {
            command.env("RUSTERPRET_CACHE", Self::CACHE);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("rusterpret must start");
        let mut output = BufReader::new(child.stdout.take().expect("piped stdout"));
        let mut address = String::new();
        while address.is_empty() {
            let mut line = String::new();
            assert!(
                output.read_line(&mut line).expect("startup output") > 0,
                "rusterpret ended during startup"
            );
            if let Some(rest) = line.trim().strip_prefix("http://") {
                address = rest.split('/').next().unwrap_or(rest).to_owned();
            }
        }
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                let _ = sender.send(line);
            }
        });
        Live {
            child,
            address,
            directory,
            file,
            log: Mutex::new(receiver),
        }
    }

    fn logged(&self, expected: &str) -> String {
        let log = self.log.lock().expect("log");
        loop {
            let line = log
                .recv_timeout(Gate::PATIENCE)
                .unwrap_or_else(|_| panic!("the server never logged `{expected}`"));
            if line.contains(expected) {
                return line;
            }
        }
    }

    fn ended(&mut self) -> bool {
        drop(self.child.stdin.take());
        let log = self.log.lock().expect("log");
        loop {
            match log.recv_timeout(Gate::PATIENCE) {
                Ok(_) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return true,
                Err(mpsc::RecvTimeoutError::Timeout) => return false,
            }
        }
    }

    fn through(&self, gate: &Gate, target: &str, page: &str) -> Reply {
        thread::scope(|scope| {
            let reply = scope.spawn(|| self.get(target));
            gate.next(page).release();
            reply.join().expect("request")
        })
    }

    fn state(reply: &Reply) -> (u16, &str, &str, &str) {
        (
            reply.status,
            reply.body.as_str(),
            reply.header("x-rusterpret-version"),
            reply.header("x-rusterpret-prepared"),
        )
    }

    fn write(&self, source: &str) {
        fs::write(&self.file, source).expect("source file");
    }

    fn send(&self, raw: &[u8]) -> Reply {
        let mut stream = TcpStream::connect(&self.address).expect("connection to rusterpret");
        stream
            .set_read_timeout(Some(Duration::from_secs(60)))
            .expect("read timeout");
        let _ = stream.write_all(raw);
        if !raw.windows(4).any(|window| window == b"\r\n\r\n") {
            let _ = stream.shutdown(Shutdown::Write);
        }
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        Reply::parse(&bytes)
    }

    fn get(&self, target: &str) -> Reply {
        self.send(
            format!(
                "GET {target} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
                self.address
            )
            .as_bytes(),
        )
    }

    fn run(&self, x: i32) -> Reply {
        self.get(&format!("/?x={x}"))
    }

    fn native<T>(function: impl FnOnce() -> T) -> Result<T, String> {
        panic::catch_unwind(panic::AssertUnwindSafe(function)).map_err(|payload| {
            let text = payload
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned());
            text.or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_default()
        })
    }

    fn matches(reply: &Reply, expected: Result<String, String>, case: &str) {
        match expected {
            Ok(expected) => {
                assert_eq!(reply.status, 200, "{case}: {}", reply.body);
                assert_eq!(reply.body, expected, "{case}");
            }
            Err(message) => {
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, "runtime"),
                    "{case}: native Rust panicked with `{message}`, rusterpret answered {}",
                    reply.body
                );
                assert!(
                    reply.body.contains(": panicked at "),
                    "{case}: {}",
                    reply.body
                );
                assert!(
                    reply.body.ends_with(&format!(":\n{message}")),
                    "{case}: native Rust panicked with `{message}`, rusterpret answered {}",
                    reply.body
                );
            }
        }
    }

    fn agrees(&self, function: fn(i32) -> i32, x: i32) {
        let expected = Self::native(|| function(x).to_string());
        Self::matches(&self.run(x), expected, &format!("x={x}"));
    }

    fn agrees_on_text(&self, function: fn(i32) -> String, x: i32) {
        let reply = self.run(x);
        if reply.status == 200 {
            assert_eq!(reply.header("content-type"), Self::HTML, "x={x}");
        }
        Self::matches(&reply, Self::native(|| function(x)), &format!("x={x}"));
    }

    fn agrees_on_text_samples(&self, function: fn(i32) -> String) {
        let edges = [
            i32::MIN,
            i32::MIN + 1,
            -1_073_741_825,
            -65_537,
            65_536,
            1_073_741_824,
            i32::MAX,
        ];
        for x in (-60..=60).chain(edges) {
            self.agrees_on_text(function, x);
        }
        let mut random = Random::seeded();
        for _ in 0..Random::rounds() / 3 {
            self.agrees_on_text(function, random.number());
        }
    }

    fn agrees_on_samples(&self, function: fn(i32) -> i32) {
        assert_eq!(
            Self::native(|| std::hint::black_box(i32::MAX) + 1),
            Err(String::from("attempt to add with overflow")),
            "native Rust must run with overflow checks"
        );
        let edges = [
            i32::MIN,
            i32::MIN + 1,
            -1_073_741_825,
            -1_073_741_824,
            1_073_741_823,
            1_073_741_824,
            i32::MAX,
        ];
        for x in (-150..=150).chain(edges) {
            self.agrees(function, x);
        }
        let mut random = Random::seeded();
        for _ in 0..Random::rounds() {
            self.agrees(function, random.number());
        }
    }

    fn rejects(&self, source: &str, expected: &str) -> Reply {
        self.write(source);
        let reply = self.run(7);
        assert_eq!(reply.status, 501, "{source}\n{}", reply.body);
        assert_eq!(reply.header("x-rusterpret-error"), "unsupported");
        assert!(
            reply.body.contains(expected),
            "{source}\nexpected `{expected}` in:\n{}",
            reply.body
        );
        assert!(
            reply.body.contains(concat!(
                "Version ",
                env!("CARGO_PKG_VERSION"),
                " interprets"
            )),
            "{}",
            reply.body
        );
        reply
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.directory);
    }
}

#[test]
fn example_is_served_at_the_root_like_native_rust() {
    let live = Live::start("example", Live::EXAMPLE);
    let expected = calculator::run().to_string();
    for target in ["/", "/run", "/?x=5", "/?other=1", "/?x=abc"] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, expected.as_str()),
            "{target}"
        );
    }

    live.write("pub fn run() -> i32 {\n    let x = 8;\n    x * 4\n}\n");
    let first = live.get("/");
    assert_eq!((first.status, first.body.as_str()), (200, "32"));
    assert_eq!(
        (
            first.header("x-rusterpret-version"),
            first.header("x-rusterpret-prepared")
        ),
        ("2", "fresh")
    );
    live.write("pub fn run() -> i32 {\n    let x = 9;\n    x * 4\n}\n");
    let second = live.get("/");
    assert_eq!(
        (second.body.as_str(), second.header("x-rusterpret-version")),
        ("36", "3")
    );
    let third = live.get("/");
    assert_eq!(
        (third.body.as_str(), third.header("x-rusterpret-prepared")),
        ("36", "reused")
    );
}

#[test]
fn parameter_program_answers_like_native_rust() {
    let live = Live::start("doubled", Live::DOUBLED);
    let seven = live.run(7);
    assert_eq!((seven.status, seven.body.as_str()), (200, "14"));
    assert_eq!(seven.header("content-type"), "text/plain; charset=utf-8");
    let negative = live.run(-1);
    assert_eq!((negative.status, negative.body.as_str()), (200, "0"));
    let legacy = live.get("/run?x=7");
    assert_eq!((legacy.status, legacy.body.as_str()), (200, "14"));
    live.agrees_on_samples(doubled::run);
}

#[test]
fn edit_is_live_and_the_prepared_version_is_reused() {
    let live = Live::start("edit", Live::DOUBLED);
    let before = live.run(7);
    assert_eq!(
        (before.body.as_str(), before.header("x-rusterpret-version")),
        ("14", "1")
    );
    assert_eq!(before.header("x-rusterpret-prepared"), "fresh");

    live.write(Live::TRIPLED);
    let first = live.run(7);
    assert_eq!((first.status, first.body.as_str()), (200, "21"));
    assert_eq!(
        (
            first.header("x-rusterpret-version"),
            first.header("x-rusterpret-prepared")
        ),
        ("2", "fresh")
    );
    let second = live.run(8);
    assert_eq!((second.status, second.body.as_str()), (200, "24"));
    assert_eq!(
        (
            second.header("x-rusterpret-version"),
            second.header("x-rusterpret-prepared")
        ),
        ("2", "reused")
    );
    assert_eq!(Live::native(|| tripled::run(7)), Ok(21));
    assert_eq!(Live::native(|| tripled::run(8)), Ok(24));
    live.agrees_on_samples(tripled::run);
    assert_eq!(live.run(7).header("x-rusterpret-version"), "2");
}

#[test]
fn type_error_returns_the_diagnostic_and_recovers() {
    let live = Live::start("diagnostic", Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");

    live.write("pub fn run(x: i32) -> i32 {\n    let wrong: bool = x * 2;\n    wrong\n}\n");
    let broken = live.run(7);
    assert_eq!(broken.status, 500, "{}", broken.body);
    assert!(broken.body.contains("does not compile"), "{}", broken.body);
    assert!(
        broken.body.contains("error[E0308]: mismatched types"),
        "{}",
        broken.body
    );
    assert!(broken.body.contains("live.rs:2:23"), "{}", broken.body);
    assert_eq!(broken.header("x-rusterpret-error"), "diagnostic");
    assert_eq!(broken.header("x-rusterpret-prepared"), "fresh");
    let again = live.run(7);
    assert_eq!(
        (again.status, again.header("x-rusterpret-prepared")),
        (500, "reused")
    );
    assert_eq!(again.body, broken.body);

    live.write(Live::DOUBLED);
    let fixed = live.run(7);
    assert_eq!((fixed.status, fixed.body.as_str()), (200, "14"));
    assert_eq!(fixed.header("x-rusterpret-version"), "3");
    assert_eq!(fixed.header("x-rusterpret-error"), "");
}

#[test]
fn borrow_error_is_a_diagnostic() {
    let live = Live::start(
        "borrow",
        "pub fn run(x: i32) -> i32 {\n    let y;\n    if x > 0 { y = 1; }\n    y\n}\n",
    );
    let reply = live.run(7);
    assert_eq!(reply.status, 500, "{}", reply.body);
    assert!(reply.body.contains("error[E0381]"), "{}", reply.body);
}

#[test]
fn invalid_x_is_rejected_with_400() {
    let live = Live::start("invalid", Live::DOUBLED);
    let targets = [
        "/",
        "/?",
        "/run",
        "/run?",
        "/run?x",
        "/run?x=",
        "/run?x=abc",
        "/run?x=1.5",
        "/run?x=7%20",
        "/run?x=+7",
        "/run?x=0x10",
        "/run?x=2147483648",
        "/run?x=-2147483649",
        "/run?x=99999999999999999999",
        "/run?x=7&x=8",
        "/run?y=7",
        "/run?x=%ZZ",
        "/run?x=%FF",
    ];
    for target in targets {
        let reply = live.get(target);
        assert_eq!(reply.status, 400, "{target}: {}", reply.body);
        assert!(
            reply.body.contains("Parameter x"),
            "{target}: {}",
            reply.body
        );
    }
    for (target, expected) in [
        ("/run?x=%2D1", "0"),
        ("/run?x=%37", "14"),
        ("/run?x=007&y=1", "14"),
        ("/run?x=-0", "0"),
    ] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, expected),
            "{target}"
        );
    }
}

#[test]
fn supported_scope_answers_like_native_rust() {
    let live = Live::start("scope", Live::SCOPE);
    for (x, expected) in [(0, 24), (3, 25), (-4, 176), (9, 1_088_665)] {
        assert_eq!(Live::native(|| scope::run(x)), Ok(expected), "x={x}");
        let reply = live.run(x);
        assert_eq!(
            (reply.status, reply.body),
            (200, expected.to_string()),
            "x={x}"
        );
    }
    live.agrees_on_samples(scope::run);
}

#[test]
fn text_pages_answer_like_native_rust() {
    let live = Live::start("page", Live::PAGE);
    let edges = [
        i32::MIN,
        -1_073_741_825,
        715_827_882,
        715_827_883,
        1_073_741_824,
        i32::MAX,
    ];
    for x in (-20..=20).chain(edges) {
        live.agrees_on_text(page::run, x);
    }
    let mut random = Random::seeded();
    for _ in 0..Random::rounds() {
        live.agrees_on_text(page::run, random.number());
    }

    live.write("pub fn run() -> &'static str {\n    \"<p>fixed</p>\"\n}\n");
    let fixed = live.get("/");
    assert_eq!(
        (
            fixed.status,
            fixed.body.as_str(),
            fixed.header("content-type")
        ),
        (200, "<p>fixed</p>", Live::HTML)
    );
    assert_eq!(
        fixed.header("content-security-policy"),
        "default-src 'self'; frame-ancestors 'none'"
    );

    live.write("pub fn run() -> String {\n    let mut page = String::new();\n    let mut row = 0;\n    while row < 20000 {\n        page.push_str(&format!(\"<tr><td>{row}</td><td>{}</td></tr>\\n\", row * 2));\n        row = row + 1;\n    }\n    page = page + \"done\";\n    page\n}\n");
    let mut expected = String::new();
    for row in 0..20000 {
        expected.push_str(&format!("<tr><td>{row}</td><td>{}</td></tr>\n", row * 2));
    }
    expected.push_str("done");
    let table = live.get("/");
    assert_eq!(table.status, 200, "{}", table.body);
    assert!(table.body == expected, "the table differs from native Rust");

    live.write("pub fn run() -> String {\n    let mut text = String::from(\"ab\");\n    loop {\n        text = text.clone() + &text;\n    }\n}\n");
    let grown = live.get("/");
    assert_eq!(grown.status, 500, "{}", grown.body);
    assert!(
        grown.body.contains("memory limit of 64 MiB exceeded"),
        "{}",
        grown.body
    );
    live.write(Live::PAGE);
    live.agrees_on_text(page::run, 7);
}

#[test]
fn constructs_beyond_the_promised_scope_answer_like_native_rust() {
    let live = Live::start("extras", Live::EXTRAS);
    for (x, expected) in [(-1, 102), (0, 201), (4, 313), (41, 1_276)] {
        assert_eq!(Live::native(|| extras::run(x)), Ok(expected), "x={x}");
        let reply = live.run(x);
        assert_eq!(
            (reply.status, reply.body),
            (200, expected.to_string()),
            "x={x}"
        );
    }
    live.agrees_on_samples(extras::run);
    live.write(Live::FIB);
    for x in 0..=20 {
        live.agrees(fib::run, x);
    }
}

#[test]
fn plain_pairs_of_number_and_flag_answer_like_native_rust() {
    let live = Live::start("pair", Live::PAIR);
    assert_eq!(Live::native(|| pair::run(21)), Ok(21));
    let reply = live.run(21);
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "21"),
        "{}",
        reply.body
    );
    live.agrees_on_samples(pair::run);

    live.write(Live::PAIR_FLAG);
    for (x, expected) in [(-3, 1), (0, 1), (4, 101)] {
        assert_eq!(Live::native(|| pair_flag::run(x)), Ok(expected), "x={x}");
        let reply = live.run(x);
        assert_eq!(
            (reply.status, reply.body),
            (200, expected.to_string()),
            "x={x}"
        );
    }
    live.agrees_on_samples(pair_flag::run);

    live.write(Live::PAIR_OVERFLOW);
    assert_eq!(
        Live::native(|| pair_overflow::run(i32::MAX)),
        Err(String::from("attempt to add with overflow"))
    );
    let overflow = live.run(i32::MAX);
    assert_eq!(overflow.status, 500, "{}", overflow.body);
    assert_eq!(
        overflow.body,
        format!(
            "rusterpret: runtime error in `next`: panicked at {}:3:6:\nattempt to add with overflow",
            live.file.display()
        )
    );
    assert_eq!(Live::native(|| pair_overflow::run(41)), Ok(42));
    assert_eq!(live.run(41).body, "42");
    live.agrees_on_samples(pair_overflow::run);

    live.write(Live::PAIR_SHAPES);
    live.agrees_on_samples(pair_shapes::run);
}

#[test]
fn rust_outside_the_scope_is_reported() {
    let live = Live::start("unsupported", Live::DOUBLED);
    let entry = "`pub fn run` with parameters of integer types, `bool` or `&str`, returning an integer, `String` or `&'static str`";
    let cases = [
        (
            "pub fn start(x: i32) -> i32 {\n    x\n}\n",
            format!("the entry point {entry} is missing"),
        ),
        (
            "pub fn run(x: f64) -> i32 {\n    x as i32\n}\n",
            format!("line 1, column 1: the entry point must be {entry}"),
        ),
        (
            "fn run(x: i32) -> i32 {\n    x\n}\n",
            format!("line 1, column 1: the entry point must be {entry}"),
        ),
        (
            "pub fn run<T: Default>(x: i32) -> i32 {\n    let _unused = T::default();\n    x\n}\n",
            format!("line 1, column 1: the entry point must be {entry}"),
        ),
        (
            "pub fn run(x: i32) -> Vec<i32> {\n    vec![x]\n}\n",
            format!("line 1, column 1: the entry point must be {entry}"),
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let mut y = x;\n    unsafe {\n        std::arch::asm!(\"/* {0} */\", inout(reg) y);\n    }\n    y\n}\n",
            String::from("line 4, column 9: inline assembly"),
        ),
    ];
    for (source, expected) in &cases {
        let reply = live.rejects(source, expected);
        assert_eq!(
            reply.body.matches("\n  line ").count(),
            usize::from(expected.starts_with("line "))
        );
    }
    for (source, function) in [
        (
            "pub fn run(x: i32) -> String {\n    match std::fs::read_to_string(\"/nothing\") {\n        Ok(text) => text,\n        Err(error) => format!(\"{x} {error}\"),\n    }\n}\n",
            "open64`",
        ),
        (
            "pub fn run(x: i32) -> String {\n    match std::env::var(\"HOME\") {\n        Ok(text) => text,\n        Err(error) => format!(\"{x} {error}\"),\n    }\n}\n",
            "`getenv`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    std::thread::spawn(move || x + 1).join().unwrap_or(0)\n}\n",
            "`getenv`",
        ),
    ] {
        live.write(source);
        let reached = live.run(7);
        assert_eq!(
            (reached.status, reached.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{}",
            reached.body
        );
        assert!(
            reached
                .body
                .contains("the program reached a call to the foreign function `"),
            "{}",
            reached.body
        );
        assert!(reached.body.contains(function), "{}", reached.body);
        assert!(
            reached.body.ends_with("which is not supported yet"),
            "{}",
            reached.body
        );
    }
    live.write(Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn floats_of_unusual_width_are_reported_or_right() {
    let source = format!("#![feature(f16, f128)]\n\n{}", Live::EXOTIC);
    let live = Live::start("exotic", &source);
    let cases = exotic::run(u32::MAX, 0) as u32;
    let mut reported = 0;
    for case in 0..cases {
        for x in [0, 1, 4, 1_000, 40_000, u64::MAX / 3, u64::MAX] {
            let reply = live.get(&format!("/?k={case}&x={x}"));
            if reply.status == 501 {
                assert_eq!(reply.header("x-rusterpret-error"), "unsupported");
                assert!(reply.body.contains("f16") || reply.body.contains("f128"));
                reported += 1;
            } else {
                assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, exotic::run(case, x).to_string().as_str()),
                    "case {case}, x={x}"
                );
            }
        }
    }
    assert!(reported > 0, "no case was reported as unsupported");
}

#[test]
fn library_functions_are_translated_once_per_analysis_process() {
    let live = Live::start("stock", Live::DOUBLED);
    let prepared = |source: &str, x: i32| {
        live.write(source);
        let reply = live.run(x);
        assert_eq!(
            reply.header("x-rusterpret-prepared"),
            "fresh",
            "{}",
            reply.body
        );
        let line = live.logged("library functions kept");
        let numbers: Vec<u32> = line
            .rsplit('(')
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|word| word.parse().ok())
            .collect();
        assert_eq!(numbers.len(), 2, "{line}");
        (reply.body, numbers[0], numbers[1])
    };
    let variant = format!("{}\n", Live::DOUBLED);
    let (first, seed, added) = prepared(Live::DOUBLED, 7);
    assert_eq!(first, "14");
    assert!(
        seed > 0,
        "an analysis process must start with the library functions of a panic"
    );
    let kept = seed + added;
    let (second, again, more) = prepared(&variant, 7);
    assert_eq!((second.as_str(), again, more), ("14", kept, 0));
    let (text, before, grown) = prepared(Live::COLLECTIONS, 39);
    assert_eq!(text, collections::run(39));
    assert_eq!(before, kept);
    assert!(
        grown > 0,
        "a page that uses more of the library must add to the kept functions"
    );
    let (back, all, none) = prepared(Live::DOUBLED, 7);
    assert_eq!((back.as_str(), all, none), ("14", kept + grown, 0));
    let (text, all, none) = prepared(Live::COLLECTIONS, 39);
    assert_eq!((text, all, none), (collections::run(39), kept + grown, 0));
    live.write(Live::SYSTEM);
    live.agrees_on_text(system::run, 39);
    live.write(Live::ABSTRACTIONS);
    live.agrees_on_text(abstractions::run, 39);
    live.write(Live::SYSTEM);
    live.agrees_on_text(system::run, -7);
}

#[test]
fn seed_of_an_analysis_process_is_kept_in_the_cache_folder() {
    drop(Live::start("seed-shared", Live::DOUBLED));
    let version = concat!(env!("CARGO_PKG_VERSION"), "-");
    let named = |path: &PathBuf, start: &str| {
        path.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(start))
    };
    let shared = fs::read_dir(Live::CACHE)
        .expect("cache folder")
        .map(|entry| entry.expect("entry").path())
        .find(|path| named(path, version))
        .expect("the prepared library of this version");
    let cache = Live::directory("seed-cache");
    let folder = cache.join(shared.file_name().expect("name"));
    fs::create_dir_all(&folder).expect("folder");
    std::os::unix::fs::symlink(shared.join("library"), folder.join("library")).expect("link");
    fs::copy(shared.join("ready"), folder.join("ready")).expect("mark");
    let seeds = || -> Vec<(PathBuf, u64, SystemTime)> {
        fs::read_dir(&folder)
            .expect("folder")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| named(path, "seed-"))
            .map(|path| {
                let data = fs::metadata(&path).expect("seed");
                (path, data.len(), data.modified().expect("time"))
            })
            .collect()
    };
    let caught = |name: &str| {
        let live = Live::kept(name, Live::UNWINDING, &cache);
        live.agrees_on_text(unwinding::run, 0);
        live.agrees_on_text(unwinding::run, 7);
    };
    assert!(seeds().is_empty());
    caught("seed-first");
    let written = seeds();
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(written[0].1 > 100_000, "{written:?}");
    caught("seed-second");
    assert_eq!(
        seeds(),
        written,
        "a seed that was read must not be written again"
    );
    fs::write(&written[0].0, b"not a seed").expect("damage");
    caught("seed-damaged");
    let repaired = seeds();
    assert_eq!(repaired.len(), 1, "{repaired:?}");
    assert!(repaired[0].1 > 100_000, "{repaired:?}");
    let mut changed = fs::read(&repaired[0].0).expect("seed");
    let middle = changed.len() / 2;
    changed[middle] ^= 0x55;
    fs::write(&repaired[0].0, &changed).expect("damage");
    caught("seed-changed");
    assert_ne!(
        fs::read(&repaired[0].0).expect("seed"),
        changed,
        "a seed with one changed byte must be replaced"
    );
}

#[test]
fn panics_are_caught_and_destructors_run_like_native_rust() {
    let live = Live::start("unwinding", Live::UNWINDING);
    live.agrees_on_text_samples(unwinding::run);
    live.write(
        "struct Loud(i32);\n\nimpl Drop for Loud {\n    fn drop(&mut self) {\n        println!(\"dropped {}\", self.0);\n    }\n}\n\npub fn run(x: i32) -> i32 {\n    let _kept = Loud(x);\n    let values = [1, 2, 3];\n    values[x as usize]\n}\n",
    );
    assert_eq!(live.run(1).body, "2");
    live.logged("dropped 1");
    let reply = live.run(9);
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "runtime"),
        "{}",
        reply.body
    );
    assert!(
        reply
            .body
            .ends_with(":\nindex out of bounds: the len is 3 but the index is 9"),
        "{}",
        reply.body
    );
    let hook = live.logged("panicked at");
    assert!(
        hook.starts_with("thread '") && hook.contains(&format!("({})", live.child.id())),
        "{hook}"
    );
    assert_eq!(
        live.logged(""),
        "index out of bounds: the len is 3 but the index is 9"
    );
    assert_eq!(live.logged(""), "dropped 9");
    live.write(
        "struct Twice;\n\nimpl Drop for Twice {\n    fn drop(&mut self) {\n        panic!(\"second\");\n    }\n}\n\npub fn run(x: i32) -> i32 {\n    let _kept = Twice;\n    if x > 0 {\n        panic!(\"first\");\n    }\n    x\n}\n",
    );
    let reply = live.run(1);
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "runtime"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("the program aborted"), "{}", reply.body);
    live.write(Live::HOOK);
    for (x, expected) in [(1, "true 1501 true 1501"), (0, "false 0 false 0")] {
        let reply = live.run(x);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, expected),
            "x={x}"
        );
    }
    live.write(Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn shared_module_updates_every_page_that_uses_it() {
    let shared = "pub fn factor() -> i32 {\n    2\n}\n";
    let page = |extra: i32| {
        format!(
            "mod shared;\n\npub fn run(x: i32) -> i32 {{\n    x * shared::factor() + {extra}\n}}\n"
        )
    };
    let live = Live::folder(
        "modules",
        &[
            ("a.rs", page(0).as_str()),
            ("b.rs", page(100).as_str()),
            ("c.rs", "pub fn run(x: i32) -> i32 {\n    x\n}\n"),
            ("shared.rs", shared),
            (
                "d.rs",
                "mod later;\n\npub fn run(x: i32) -> i32 {\n    later::twice(x)\n}\n",
            ),
            (
                "e.rs",
                "pub fn run() -> String {\n    String::from(include_str!(\"note.txt\"))\n}\n",
            ),
            ("note.txt", "first"),
        ],
    );
    let check = |target: &str, body: &str, version: &str, prepared: &str| {
        let reply = live.get(target);
        assert_eq!(
            Live::state(&reply),
            (200, body, version, prepared),
            "{target}"
        );
    };
    check("/a?x=7", "14", "1", "fresh");
    check("/b?x=7", "114", "1", "fresh");
    check("/c?x=7", "7", "1", "fresh");
    check("/a?x=7", "14", "1", "reused");
    fs::write(
        live.site("shared.rs"),
        "pub fn factor() -> i32 {\n    3\n}\n",
    )
    .expect("edit");
    check("/a?x=7", "21", "2", "fresh");
    check("/b?x=7", "121", "2", "fresh");
    check("/c?x=7", "7", "1", "reused");
    check("/a?x=7", "21", "2", "reused");

    let missing = live.get("/d?x=7");
    assert_eq!(
        (missing.status, missing.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        missing.body
    );
    assert!(missing.body.contains("error[E0583]"), "{}", missing.body);
    assert_eq!(live.get("/d?x=7").header("x-rusterpret-prepared"), "reused");
    fs::write(
        live.site("later.rs"),
        "pub fn twice(x: i32) -> i32 {\n    x * 2\n}\n",
    )
    .expect("new module");
    check("/d?x=7", "14", "2", "fresh");
    fs::remove_file(live.site("later.rs")).expect("remove module");
    assert_eq!(live.get("/d?x=7").status, 500);
    Live::put(
        &live.site("later/mod.rs"),
        b"pub fn twice(x: i32) -> i32 {\n    x * 20\n}\n",
    );
    check("/d?x=7", "140", "4", "fresh");

    check("/e", "first", "1", "fresh");
    fs::write(live.site("note.txt"), "second").expect("edit");
    check("/e", "second", "2", "fresh");
    check("/e", "second", "2", "reused");

    fs::write(
        live.site("shared.rs"),
        "pub fn factor() -> bool {\n    3\n}\n",
    )
    .expect("break");
    let broken = live.get("/a?x=7");
    assert_eq!(broken.status, 500, "{}", broken.body);
    assert!(broken.body.contains("shared.rs:2:5"), "{}", broken.body);
    assert!(broken.body.contains("error[E0308]"), "{}", broken.body);
    fs::write(live.site("shared.rs"), shared).expect("repair");
    check("/a?x=7", "14", "4", "fresh");
}

#[test]
fn nested_modules_are_found_and_tracked() {
    let live = Live::folder(
        "nested",
        &[
            (
                "index.rs",
                "mod outer;\nmod tree;\n\npub fn run() -> i32 {\n    outer::inner::value() + outer::own() + tree::leaf::value()\n}\n",
            ),
            (
                "outer.rs",
                "pub mod inner;\n\npub fn own() -> i32 {\n    1\n}\n",
            ),
            ("outer/inner.rs", "pub fn value() -> i32 {\n    40\n}\n"),
            ("tree/mod.rs", "pub mod leaf;\n"),
            ("tree/leaf.rs", "pub fn value() -> i32 {\n    100\n}\n"),
            (
                "blog/index.rs",
                "mod parts;\n\npub fn run() -> i32 {\n    parts::count()\n}\n",
            ),
            ("blog/parts.rs", "pub fn count() -> i32 {\n    3\n}\n"),
        ],
    );
    let check = |target: &str, body: &str, version: &str, prepared: &str| {
        let reply = live.get(target);
        assert_eq!(
            Live::state(&reply),
            (200, body, version, prepared),
            "{target}: {}",
            reply.body
        );
    };
    check("/", "141", "1", "fresh");
    check("/", "141", "1", "reused");
    check("/blog/", "3", "1", "fresh");
    fs::write(
        live.site("outer/inner.rs"),
        "pub fn value() -> i32 {\n    50\n}\n",
    )
    .expect("edit");
    check("/", "151", "2", "fresh");
    check("/blog/", "3", "1", "reused");
    fs::write(
        live.site("tree/leaf.rs"),
        "pub fn value() -> i32 {\n    200\n}\n",
    )
    .expect("edit");
    check("/", "251", "3", "fresh");
    check("/", "251", "3", "reused");
    fs::write(
        live.site("blog/parts.rs"),
        "pub fn count() -> i32 {\n    4\n}\n",
    )
    .expect("edit");
    check("/blog/", "4", "2", "fresh");
    check("/", "251", "3", "reused");
}

#[test]
fn records_page_is_filtered_edited_broken_and_repaired() {
    let live = Live::folder(
        "records",
        &[
            ("vorgaenge.rs", Live::RECORDS_PAGE),
            ("records.rs", Live::RECORDS),
        ],
    );
    let open = live.get("/vorgaenge?status=offen");
    assert_eq!(
        (open.status, open.header("content-type")),
        (200, Live::HTML),
        "{}",
        open.body
    );
    assert_eq!(open.body, vorgaenge::run("offen"));
    let listed = |body: &str| -> Vec<bool> {
        ["A-101", "A-102", "A-103"]
            .iter()
            .map(|id| body.contains(id))
            .collect()
    };
    assert_eq!(listed(&open.body), [true, false, true]);
    assert_eq!(open.header("x-rusterpret-version"), "1");
    let done = live.get("/vorgaenge?status=erledigt");
    assert_eq!(done.body, vorgaenge::run("erledigt"));
    assert_eq!(listed(&done.body), [false, true, false]);
    let unknown = live.get("/vorgaenge?status=%3Cb%3E%C3%A4");
    assert_eq!(unknown.body, vorgaenge::run("<b>ä"));
    assert!(unknown.body.contains("&lt;b&gt;ä"), "{}", unknown.body);
    let missing = live.get("/vorgaenge");
    assert_eq!(missing.status, 400);
    assert_eq!(
        missing.body,
        "Parameter status is missing: `run` takes `status: &str`. Example: /vorgaenge?status=text"
    );

    let third = "            id: \"A-103\",\n            title: \"Termin bestätigen\",\n            status: Status::Open,";
    assert_eq!(Live::RECORDS.matches(third).count(), 1);
    let edited = Live::RECORDS.replace(third, &third.replace("Status::Open", "Status::Done"));
    fs::write(live.site("records.rs"), &edited).expect("edit");
    let after = live.get("/vorgaenge?status=offen");
    assert_eq!(after.status, 200, "{}", after.body);
    assert_eq!(listed(&after.body), [true, false, false]);
    assert_eq!(
        (
            after.header("x-rusterpret-version"),
            after.header("x-rusterpret-prepared")
        ),
        ("2", "fresh")
    );
    assert_eq!(
        listed(&live.get("/vorgaenge?status=erledigt").body),
        [false, true, true]
    );

    let broken = edited.replace(
        "status: Status::Done,\n        },\n    ]",
        "status: 7,\n        },\n    ]",
    );
    assert_ne!(broken, edited);
    fs::write(live.site("records.rs"), &broken).expect("break");
    let error = live.get("/vorgaenge?status=offen");
    assert_eq!(
        (error.status, error.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        error.body
    );
    assert!(
        error.body.contains("error[E0308]: mismatched types"),
        "{}",
        error.body
    );
    assert!(error.body.contains("records.rs:"), "{}", error.body);
    fs::write(live.site("records.rs"), &edited).expect("repair");
    let repaired = live.get("/vorgaenge?status=offen");
    assert_eq!(repaired.status, 200, "{}", repaired.body);
    assert_eq!(repaired.body, after.body);
    assert_eq!(repaired.header("x-rusterpret-version"), "4");
}

#[test]
fn ordinary_rust_answers_like_native_rust() {
    let live = Live::start("ordinary", Live::NUMBERS);
    live.agrees_on_text_samples(numbers::run);
    live.write(Live::SHAPES);
    live.agrees_on_text_samples(shapes::run);
    live.write(Live::COLLECTIONS);
    live.agrees_on_text_samples(collections::run);
    live.write(Live::ABSTRACTIONS);
    live.agrees_on_text_samples(abstractions::run);
    live.write(Live::SYSTEM);
    live.agrees_on_text_samples(system::run);
    live.write(Live::WAITING);
    live.agrees_on_text_samples(waiting::run);
}

#[test]
fn details_of_the_language_answer_like_native_rust() {
    let live = Live::start("details", Live::DETAILS);
    live.agrees_on_text_samples(details::run);
}

#[test]
fn integer_operations_answer_like_native_rust() {
    let live = Live::start("integers", Live::INTEGERS);
    live.agrees_on_text_samples(integers::run);
}

#[test]
fn mathematical_functions_answer_like_native_rust() {
    let live = Live::start("math", Live::MATH);
    live.agrees_on_text_samples(math::run);
}

#[test]
fn clock_of_a_page_is_the_clock_of_the_machine() {
    let live = Live::start("clock", Live::CLOCK);
    live.agrees_on_text_samples(clock::run);
    live.write(
        "use std::time::{SystemTime, UNIX_EPOCH};\n\npub fn run() -> u64 {\n    SystemTime::now()\n        .duration_since(UNIX_EPOCH)\n        .map_or(0, |since| since.as_secs())\n}\n",
    );
    let now = || {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_secs()
    };
    let before = now();
    let reply = live.get("/");
    let after = now();
    assert_eq!(reply.status, 200, "{}", reply.body);
    let seen: u64 = reply.body.parse().expect("seconds");
    assert!(
        (before..=after).contains(&seen),
        "{before} <= {seen} <= {after}"
    );
    live.write(
        "use std::time::Instant;\n\npub fn run(x: u64) -> u64 {\n    let started = Instant::now();\n    let mut sum = 0u64;\n    for n in 0..x {\n        sum = sum.wrapping_add(n * n);\n    }\n    let taken = started.elapsed().as_nanos() as u64;\n    taken.max(sum % 2)\n}\n",
    );
    let started = Instant::now();
    let reply = live.get("/?x=200000");
    let longest = started.elapsed().as_nanos() as u64;
    assert_eq!(reply.status, 200, "{}", reply.body);
    let taken: u64 = reply.body.parse().expect("nanoseconds");
    assert!(
        (1_000..=longest).contains(&taken),
        "the loop took {taken} ns inside a request of {longest} ns"
    );
}

#[test]
fn arithmetic_catalogue_answers_like_native_rust() {
    let live = Live::start("arithmetic", Live::ARITHMETIC);
    let cases = arithmetic::cases();
    assert_eq!(cases.len(), 25_456);
    let step = if Random::rounds() >= 20_000 { 1 } else { 29 };
    let first = Random::seeded().below(step) as usize;
    let mut panics = 0;
    for x in cases.into_iter().skip(first).step_by(step as usize) {
        let reply = live.run(x);
        let expected = Live::native(|| arithmetic::run(x));
        panics += usize::from(expected.is_err());
        Live::matches(&reply, expected, &format!("case {x:#x}"));
    }
    assert!(panics > 0, "no case of the sample panicked");
}

struct Suite;

impl Suite {
    const FOLDER: &'static str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/suite/numbers-arithmetic"
    );
    const FLAGS: [&'static str; 8] = [
        "--edition",
        "2024",
        "-C",
        "overflow-checks=on",
        "-C",
        "debug-assertions=on",
        "-A",
        "warnings",
    ];
    const WRAPPER: &'static str = "\npub fn run() -> i32 {\n    let _ = main();\n    0\n}\n";
    const DIFFERENT: [(&'static str, &'static str); 4] = [
        ("f16-f128-lit.rs", "unsupported"),
        ("float_math.rs", "unsupported"),
        ("int-abs-overflow.rs", "unsupported"),
        ("issue-8460.rs", "unsupported"),
    ];

    fn files() -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = fs::read_dir(Self::FOLDER)
            .expect("the cases of the compiler's test suite")
            .map(|entry| entry.expect("entry").path())
            .collect();
        files.sort();
        files
    }

    fn panic(text: &str) -> Option<String> {
        let (place, message) = text.split_once("panicked at ")?.1.split_once(":\n")?;
        let place = place.rsplit('/').next()?;
        let message = message.split("\nnote:").next()?.trim();
        Some(format!("{place}: {message}"))
    }

    fn native(source: &std::path::Path, work: &std::path::Path) -> (&'static str, String) {
        let binary = work.join(source.file_stem().expect("name"));
        let built = Command::new("rustc")
            .args(Self::FLAGS)
            .arg(source)
            .arg("-o")
            .arg(&binary)
            .current_dir(Self::FOLDER)
            .output()
            .expect("rustc must run");
        if !built.status.success() {
            return ("diagnostic", String::new());
        }
        let ran = Command::new(&binary)
            .current_dir(work)
            .output()
            .expect("the native program must run");
        match Self::panic(&String::from_utf8_lossy(&ran.stderr)) {
            _ if ran.status.success() => ("ok", String::new()),
            Some(panic) => ("panic", panic),
            None => ("ended", ran.status.to_string()),
        }
    }

    fn interpreted(live: &Live, source: &std::path::Path) -> (&'static str, String) {
        let name = source.file_name().expect("name").to_string_lossy();
        let text = fs::read_to_string(source).expect("case");
        Live::put(
            &live.site(&name),
            format!("{text}{}", Self::WRAPPER).as_bytes(),
        );
        let reply = live.get(&format!("/{}", name.trim_end_matches(".rs")));
        Live::put(&live.site(&name), text.as_bytes());
        match (reply.status, reply.header("x-rusterpret-error")) {
            (200, _) => ("ok", String::new()),
            (_, "diagnostic") => ("diagnostic", String::new()),
            (_, "unsupported") => ("unsupported", String::new()),
            (_, "runtime") => match Self::panic(&reply.body) {
                Some(panic) => ("panic", panic),
                None if reply.status == 501 => ("unsupported", String::new()),
                None => ("runtime", reply.body),
            },
            (status, kind) => ("other", format!("{status} {kind} {}", reply.body)),
        }
    }
}

#[test]
fn compiler_suite_for_arithmetic_answers_like_native_rust() {
    let live = Live::folder("suite", &[("index.rs", Live::DOUBLED)]);
    let work = live.directory.join("native");
    fs::create_dir_all(&work).expect("folder for the native programs");
    let files = Suite::files();
    assert_eq!(files.len(), 70);
    for source in &files {
        let name = source.file_name().expect("name").to_string_lossy();
        fs::copy(source, live.site(&name)).expect("case in the site");
    }
    let step = if Random::rounds() >= 20_000 { 1 } else { 7 };
    for source in files.iter().step_by(step) {
        let name = source.file_name().expect("name").to_string_lossy();
        let native = Suite::native(source, &work);
        let interpreted = Suite::interpreted(&live, source);
        match Suite::DIFFERENT.iter().find(|(case, _)| *case == name) {
            Some((_, kind)) => assert_eq!(interpreted.0, *kind, "{name}: {}", interpreted.1),
            None => assert_eq!(interpreted, native, "{name}"),
        }
    }
}

#[test]
fn parameters_are_taken_from_the_address_by_name() {
    let live = Live::start(
        "parameters",
        "pub fn run(name: &str, count: u8, loud: bool, shift: i64) -> String {\n    let text = name.repeat(usize::from(count));\n    let text = if loud { text.to_uppercase() } else { text };\n    println!(\"printed {name} {shift}\");\n    format!(\"{text} {}\", shift - 1)\n}\n",
    );
    let good = live.get("/?shift=-9000000000&loud=true&count=2&name=gr%C3%BC%C3%9F+dich%26");
    assert_eq!(
        (good.status, good.body.as_str()),
        (200, "GRÜSS DICH&GRÜSS DICH& -9000000001")
    );
    live.logged("printed grüß dich& -9000000000");
    for (target, expected) in [
        (
            "/?name=a&count=2&loud=true",
            "Parameter shift is missing: `run` takes `shift: i64`. Example: /?shift=7",
        ),
        (
            "/?name=a&count=256&loud=true&shift=1",
            "Parameter count must be an integer in the u8 range (0 to 255).",
        ),
        (
            "/?name=a&count=-1&loud=true&shift=1",
            "Parameter count must be an integer in the u8 range (0 to 255).",
        ),
        (
            "/?name=a&count=1&loud=yes&shift=1",
            "Parameter loud must be `true` or `false`.",
        ),
        (
            "/?name=a&name=b&count=1&loud=true&shift=1",
            "Parameter name was given more than once.",
        ),
        (
            "/?name=%FF&count=1&loud=true&shift=1",
            "Parameter name is not valid percent-encoded UTF-8.",
        ),
        (
            "/?count=1&loud=true&shift=1",
            "Parameter name is missing: `run` takes `name: &str`. Example: /?name=text",
        ),
    ] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (400, expected),
            "{target}"
        );
    }
    let empty = live.get("/?name=&count=0&loud=false&shift=9223372036854775807");
    assert_eq!(
        (empty.status, empty.body.as_str()),
        (200, " 9223372036854775806")
    );
    let overflow = live.get("/?name=&count=0&loud=false&shift=-9223372036854775808");
    assert_eq!(overflow.status, 500, "{}", overflow.body);
    assert!(
        overflow.body.ends_with("attempt to subtract with overflow"),
        "{}",
        overflow.body
    );
}

#[test]
fn limits_stop_runaway_programs() {
    let live = Live::start("limits", Live::DOUBLED);
    let cases = [
        (
            "fn down(n: i32) -> i32 {\n    down(n)\n}\n\npub fn run(x: i32) -> i32 {\n    down(x)\n}\n",
            "runtime error in `down`: call depth limit of 1000 exceeded",
        ),
        (
            "fn slow(n: i32) -> i32 {\n    if n < 2 { n } else { slow(n - 1) + slow(n - 2) }\n}\n\npub fn run(x: i32) -> i32 {\n    slow(x + 33)\n}\n",
            "runtime error in `slow`: step limit of 100000000 exceeded",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    loop {\n        if x == 1 { return 1; }\n    }\n}\n",
            "runtime error in `run`: step limit of 100000000 exceeded",
        ),
    ];
    for (source, expected) in cases {
        live.write(source);
        let reply = live.run(7);
        assert_eq!(reply.status, 500, "{source}\n{}", reply.body);
        assert!(reply.body.contains(expected), "{source}\n{}", reply.body);
        assert_eq!(live.get("/nothing").status, 404);
    }
    let finished = live.run(1);
    assert_eq!((finished.status, finished.body.as_str()), (200, "1"));
    live.write(Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn overflow_is_a_runtime_error() {
    let live = Live::start("overflow", Live::DOUBLED);
    let file = live.file.display().to_string();
    let reply = live.run(2_000_000_000);
    assert_eq!(reply.status, 500);
    assert_eq!(reply.header("x-rusterpret-error"), "runtime");
    assert_eq!(
        reply.body,
        format!(
            "rusterpret: runtime error in `double`: panicked at {file}:2:5:\nattempt to multiply with overflow"
        )
    );
    live.write("pub fn run(x: i32) -> i32 {\n    let low = x - 1;\n    low + 2147483647\n}\n");
    assert_eq!(
        live.run(i32::MIN).body,
        format!(
            "rusterpret: runtime error in `run`: panicked at {file}:2:15:\nattempt to subtract with overflow"
        )
    );
    assert_eq!(
        live.run(2).body,
        format!(
            "rusterpret: runtime error in `run`: panicked at {file}:3:5:\nattempt to add with overflow"
        )
    );
    assert_eq!(live.run(1).body, "2147483647");
}

#[test]
fn http_edges_are_answered() {
    let live = Live::start("http", Live::DOUBLED);
    let found = live.run(7);
    assert_eq!(found.header("cache-control"), "no-store");
    assert_eq!(found.header("x-content-type-options"), "nosniff");
    assert_eq!(
        found.header("content-security-policy"),
        "default-src 'none'; frame-ancestors 'none'"
    );
    assert_eq!(found.header("referrer-policy"), "no-referrer");
    assert_eq!(found.header("content-length"), "2");
    assert!(
        found
            .header("x-rusterpret-steps")
            .parse::<u64>()
            .is_ok_and(|steps| steps > 0)
    );

    for target in [
        "/index.html",
        "/run/",
        "/Run?x=7",
        "/favicon.ico",
        "/run%3Fx=7",
    ] {
        assert_eq!(live.get(target).status, 404, "{target}");
    }
    let post = live.send(b"POST /run?x=7 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n");
    assert_eq!((post.status, post.header("allow")), (405, "GET"));
    for raw in [
        &b"\r\n\r\n"[..],
        b"GET\r\n\r\n",
        b"GET /run?x=7\r\n\r\n",
        b"GET /run?x=7 HTTP/2\r\n\r\n",
        b"GET run?x=7 HTTP/1.1\r\n\r\n",
        b"GET /run?x=7 HTTP/1.1 extra\r\n\r\n",
        b"\xff\xfe /run HTTP/1.1\r\n\r\n",
        b"GET /run?x=7 HTTP/1.1\r\n",
        b"GET /run?x=7\nX-Injected:1 HTTP/1.1\r\n\r\n",
        b"GET /run?x=\0 HTTP/1.1\r\n\r\n",
        b"GET /run?x=7\x7f HTTP/1.1\r\n\r\n",
        b"GET /run?x=7 HTTP/1.1junk\r\n\r\n",
        b"GET /run?x=7 HTTP/1.\x01\r\n\r\n",
        b"GET /run?x=7 HTTP/1.9\r\n\r\n",
        b" /run?x=7 HTTP/1.1\r\n\r\n",
    ] {
        assert_eq!(
            live.send(raw).status,
            400,
            "{}",
            String::from_utf8_lossy(raw)
        );
    }
    let mut oversized = b"GET /run?x=7 HTTP/1.1\r\nX-Padding: ".to_vec();
    oversized.extend(std::iter::repeat_n(b'a', 20_000));
    oversized.extend_from_slice(b"\r\n\r\n");
    assert_eq!(live.send(&oversized).status, 431);
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn slow_client_gets_a_timeout() {
    let live = Live::start("slow", Live::DOUBLED);
    let mut stream = TcpStream::connect(&live.address).expect("connection to rusterpret");
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .expect("read timeout");
    stream
        .write_all(b"GET /run?x=7 HTTP/1.1\r\n")
        .expect("partial request");
    assert_eq!(live.run(7).body, "14");
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    assert_eq!(Reply::parse(&bytes).status, 408);
}

#[test]
fn idle_connection_is_closed_without_an_answer() {
    let live = Live::start("idle", Live::DOUBLED);
    let mut stream = TcpStream::connect(&live.address).expect("connection to rusterpret");
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .expect("read timeout");
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    assert_eq!(String::from_utf8_lossy(&bytes), "");
    assert_eq!(live.send(b"").status, 0);
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn random_requests_never_take_the_server_down() {
    let live = Live::start("random", Live::DOUBLED);
    let mut random = Random::seeded();
    let printable = b"abcxyzXRUNrun0123456789 /?&=%+-.:#\r\n\t\"'<>\\";
    let every: Vec<u8> = (0..=255).collect();
    for round in 0..Random::rounds() {
        let raw = match random.below(4) {
            0 => random.bytes(&every, 300),
            1 => [
                &b"GET /"[..],
                &random.bytes(printable, 80),
                b" HTTP/1.1\r\n\r\n",
            ]
            .concat(),
            2 => [
                &b"GET /run?"[..],
                &random.bytes(b"x=&%+-0123456789abcdefXYZ", 40),
                b" HTTP/1.1\r\n\r\n",
            ]
            .concat(),
            _ => [
                &random.bytes(printable, 12)[..],
                b" /run?x=",
                random.below(100).to_string().as_bytes(),
                b" HTTP/1.1\r\n\r\n",
            ]
            .concat(),
        };
        let reply = live.send(&raw);
        let overflowed = reply.status == 500 && reply.body.contains("i32 overflow");
        let silent = reply.status == 0 && raw.is_empty();
        assert!(
            overflowed || silent || matches!(reply.status, 200 | 400 | 404 | 405 | 431),
            "round {round}: status {} for {:?}",
            reply.status,
            String::from_utf8_lossy(&raw)
        );
    }
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn parallel_requests_share_one_prepared_version() {
    let live = Live::start("parallel", Live::DOUBLED);
    thread::scope(|scope| {
        for worker in 0..8 {
            let live = &live;
            scope.spawn(move || {
                for x in 0..40 {
                    let reply = live.run(worker * 100 + x);
                    assert_eq!(
                        (reply.status, reply.body.clone()),
                        (200, ((worker * 100 + x) * 2).to_string())
                    );
                    assert_eq!(reply.header("x-rusterpret-version"), "1");
                }
            });
        }
    });
    live.write(Live::TRIPLED);
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let reply = live.run(5);
                assert_eq!(
                    (reply.body.as_str(), reply.header("x-rusterpret-version")),
                    ("15", "2")
                );
            });
        }
    });
}

#[test]
fn prepared_page_answers_while_another_page_is_in_analysis() {
    let gate = Gate::open();
    let live = Live::gated(
        "independent",
        &[
            ("a.rs", "pub fn run() -> i32 {\n    1\n}\n"),
            ("b.rs", "pub fn run() -> i32 {\n    2\n}\n"),
            ("c.rs", "pub fn run() -> i32 {\n    3\n}\n"),
            ("note.html", "<p>note</p>\n"),
        ],
        &gate,
    );
    let prepared = live.through(&gate, "/b", "b.rs");
    assert_eq!(Live::state(&prepared), (200, "2", "1", "fresh"));
    thread::scope(|scope| {
        let analysed = scope.spawn(|| live.get("/a"));
        let held = gate.next("a.rs");
        for _ in 0..3 {
            assert_eq!(Live::state(&live.get("/b")), (200, "2", "1", "reused"));
        }
        assert_eq!(live.get("/note").body, "<p>note</p>\n");
        assert_eq!(live.get("/missing").status, 404);
        let third = live.through(&gate, "/c", "c.rs");
        assert_eq!(Live::state(&third), (200, "3", "1", "fresh"));
        held.release();
        let analysed = analysed.join().expect("request");
        assert_eq!(Live::state(&analysed), (200, "1", "1", "fresh"));
    });
}

#[test]
fn requests_for_the_same_new_content_share_one_preparation() {
    let gate = Gate::open();
    let live = Live::gated(
        "shared",
        &[("a.rs", "pub fn run() -> i32 {\n    1\n}\n")],
        &gate,
    );
    thread::scope(|scope| {
        let first = scope.spawn(|| live.get("/a"));
        let held = gate.next("a.rs");
        let others: Vec<_> = (0..3).map(|_| scope.spawn(|| live.get("/a"))).collect();
        for _ in 0..3 {
            live.logged("a.rs waits for the preparation of version 1");
        }
        held.release();
        let first = first.join().expect("request");
        assert_eq!(Live::state(&first), (200, "1", "1", "fresh"));
        for other in others {
            let other = other.join().expect("request");
            assert_eq!(Live::state(&other), (200, "1", "1", "shared"));
        }
    });
    assert_eq!(Live::state(&live.get("/a")), (200, "1", "1", "reused"));
    fs::write(live.site("a.rs"), "pub fn run() -> i32 {\n    2\n}\n").expect("edit");
    let edited = live.through(&gate, "/a", "a.rs");
    assert_eq!(Live::state(&edited), (200, "2", "2", "fresh"));
}

#[test]
fn older_preparation_never_replaces_a_newer_one() {
    let gate = Gate::open();
    let live = Live::gated(
        "order",
        &[("a.rs", "pub fn run() -> i32 {\n    1\n}\n")],
        &gate,
    );
    let first = live.through(&gate, "/a", "a.rs");
    assert_eq!(Live::state(&first), (200, "1", "1", "fresh"));
    thread::scope(|scope| {
        fs::write(live.site("a.rs"), "pub fn run() -> i32 {\n    2\n}\n").expect("edit");
        let older = scope.spawn(|| live.get("/a"));
        let held_older = gate.next("a.rs");
        fs::write(live.site("a.rs"), "pub fn run() -> i32 {\n    3\n}\n").expect("edit");
        let newer = scope.spawn(|| live.get("/a"));
        let held_newer = gate.next("a.rs");
        held_newer.release();
        let newer = newer.join().expect("request");
        assert_eq!(Live::state(&newer), (200, "3", "3", "fresh"));
        assert_eq!(Live::state(&live.get("/a")), (200, "3", "3", "reused"));
        held_older.release();
        let older = older.join().expect("request");
        assert_eq!(Live::state(&older), (200, "2", "2", "fresh"));
    });
    assert_eq!(Live::state(&live.get("/a")), (200, "3", "3", "reused"));
}

#[test]
fn compiler_failures_are_answered_and_the_next_request_is_served() {
    let gate = Gate::open();
    let live = Live::gated(
        "failure",
        &[
            ("a.rs", "pub fn run() -> i32 {\n    1\n}\n"),
            ("b.rs", "pub fn run() -> i32 {\n    2\n}\n"),
        ],
        &gate,
    );
    let prepared = live.through(&gate, "/b", "b.rs");
    assert_eq!(Live::state(&prepared), (200, "2", "1", "fresh"));
    let server = live.child.id().to_string();
    let cases = [
        ("abort", "the analysis process ended while analysing a.rs"),
        ("kill", "the analysis process ended while analysing a.rs"),
        ("panic", "the Rust compiler crashed while analysing a.rs"),
    ];
    for (round, (failure, expected)) in cases.into_iter().enumerate() {
        let source = format!("pub fn run() -> i32 {{\n    {round}\n}}\n");
        fs::write(live.site("a.rs"), source).expect("edit");
        let failed = thread::scope(|scope| {
            let reply = scope.spawn(|| live.get("/a"));
            let held = gate.next("a.rs");
            if failure == "kill" {
                let killed = Command::new("pkill")
                    .args(["-KILL", "-P", &server])
                    .status()
                    .expect("pkill must run");
                assert!(killed.success(), "no analysis process was found");
            } else {
                held.answer(failure);
            }
            reply.join().expect("request")
        });
        assert_eq!(failed.status, 503, "{failure}: {}", failed.body);
        assert_eq!(failed.header("x-rusterpret-error"), "compiler", "{failure}");
        assert!(failed.body.contains(expected), "{failure}: {}", failed.body);
        match failure {
            "abort" => assert!(failed.body.contains("signal: 6"), "{}", failed.body),
            "kill" => assert!(failed.body.contains("signal: 9"), "{}", failed.body),
            _ => {}
        }
        assert_eq!(Live::state(&live.get("/b")), (200, "2", "1", "reused"));
        let (body, version) = (round.to_string(), (round * 2 + 2).to_string());
        let served = live.through(&gate, "/a", "a.rs");
        assert_eq!(
            Live::state(&served),
            (200, body.as_str(), version.as_str(), "fresh")
        );
        assert_eq!(served.header("x-rusterpret-error"), "");
    }
}

#[test]
fn analysis_that_never_ends_is_stopped_at_the_limit() {
    let gate = Gate::open();
    let live = Live::limited(
        "limit",
        &[
            ("a.rs", "pub fn run() -> i32 {\n    1\n}\n"),
            ("b.rs", "pub fn run() -> i32 {\n    2\n}\n"),
        ],
        &gate,
        3,
    );
    let prepared = live.through(&gate, "/b", "b.rs");
    assert_eq!(Live::state(&prepared), (200, "2", "1", "fresh"));
    let started = Instant::now();
    thread::scope(|scope| {
        let first = scope.spawn(|| live.get("/a"));
        let held = gate.next("a.rs");
        let stuck = live.analysers();
        assert_eq!(stuck.len(), 1, "{stuck:?}");
        let others: Vec<_> = (0..2).map(|_| scope.spawn(|| live.get("/a"))).collect();
        for _ in 0..2 {
            live.logged("a.rs waits for the preparation of version 1");
        }
        assert_eq!(Live::state(&live.get("/b")), (200, "2", "1", "reused"));
        let first = first.join().expect("request");
        let waited = started.elapsed();
        assert!(
            (Duration::from_secs(3)..Duration::from_secs(20)).contains(&waited),
            "{waited:?}"
        );
        assert_eq!(first.status, 503, "{}", first.body);
        assert_eq!(first.header("x-rusterpret-error"), "compiler");
        assert_eq!(first.header("x-rusterpret-prepared"), "fresh");
        assert!(
            first
                .body
                .contains("the analysis of a.rs took longer than the limit of 3 s and was stopped"),
            "{}",
            first.body
        );
        for other in others {
            let other = other.join().expect("request");
            assert_eq!(
                (
                    other.status,
                    other.body.as_str(),
                    other.header("x-rusterpret-prepared")
                ),
                (503, first.body.as_str(), "shared")
            );
        }
        let left = live.analysers();
        assert!(
            left.iter().all(|process| !stuck.contains(process)),
            "{left:?}"
        );
        assert_eq!(Live::state(&live.get("/b")), (200, "2", "1", "reused"));
        drop(held);
    });
    let served = live.through(&gate, "/a", "a.rs");
    assert_eq!(Live::state(&served), (200, "1", "2", "fresh"));
    assert_eq!(Live::state(&live.get("/a")), (200, "1", "2", "reused"));
}

#[test]
fn waiting_for_an_analysis_process_counts_against_the_limit() {
    let gate = Gate::open();
    let pages: Vec<(String, String)> = (0..5)
        .map(|number| {
            (
                format!("p{number}.rs"),
                format!("pub fn run() -> i32 {{\n    {number}\n}}\n"),
            )
        })
        .collect();
    let files: Vec<(&str, &str)> = pages
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect();
    let live = Live::limited("crowd", &files, &gate, 3);
    let started = Instant::now();
    thread::scope(|scope| {
        let replies: Vec<_> = (0..5)
            .map(|number| {
                let live = &live;
                scope.spawn(move || live.get(&format!("/p{number}")))
            })
            .collect();
        let held: Vec<Held> = (0..4).map(|_| gate.any()).collect();
        let stuck = live.analysers();
        assert_eq!(stuck.len(), 4, "{stuck:?}");
        for reply in replies {
            let reply = reply.join().expect("request");
            assert_eq!(reply.status, 503, "{}", reply.body);
            assert_eq!(reply.header("x-rusterpret-error"), "compiler");
            assert!(reply.body.contains("the limit of 3 s"), "{}", reply.body);
        }
        let waited = started.elapsed();
        assert!(
            (Duration::from_secs(3)..Duration::from_secs(6)).contains(&waited),
            "{waited:?}"
        );
        let left = live.analysers();
        assert!(
            left.iter().all(|process| !stuck.contains(process)),
            "{left:?}"
        );
        drop(held);
    });
    fs::write(live.site("later.rs"), "pub fn run() -> i32 {\n    9\n}\n").expect("new page");
    let served = thread::scope(|scope| {
        let reply = scope.spawn(|| live.get("/later"));
        loop {
            let held = gate.any();
            if held.page == "later.rs" {
                held.release();
                break;
            }
        }
        reply.join().expect("request")
    });
    assert_eq!(Live::state(&served), (200, "9", "1", "fresh"));
}

#[test]
fn server_ends_when_its_starter_is_gone() {
    let mut tied = Live::start("tied", Live::DOUBLED);
    assert_eq!(tied.run(7).body, "14");
    assert!(tied.ended(), "the server kept running without its starter");
    assert!(tied.child.wait().expect("server").success());
    let mut loose = Live::loose("loose", Live::DOUBLED);
    drop(loose.child.stdin.take());
    assert_eq!(loose.run(7).body, "14");
    assert_eq!(loose.run(8).body, "16");
}

#[test]
fn analysis_process_killed_while_idle_is_replaced() {
    let live = Live::start("idle-kill", Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");
    let killed = Command::new("pkill")
        .args(["-KILL", "-P", &live.child.id().to_string()])
        .status()
        .expect("pkill must run");
    assert!(killed.success(), "no analysis process was found");
    live.write(Live::TRIPLED);
    let first = live.run(7);
    if first.status != 200 {
        assert_eq!(first.status, 503, "{}", first.body);
        assert_eq!(first.header("x-rusterpret-error"), "compiler");
    }
    let second = live.run(7);
    assert_eq!((second.status, second.body.as_str()), (200, "21"));
}

#[test]
fn unreadable_source_is_reported_and_recovers() {
    let live = Live::start("unreadable", Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");
    fs::remove_file(&live.file).expect("remove source");
    let missing = live.run(7);
    assert_eq!(missing.status, 500);
    assert!(missing.body.contains("cannot read"), "{}", missing.body);
    fs::write(&live.file, [0xff, 0xfe, 0xfd]).expect("binary source");
    assert!(live.run(7).body.contains("cannot read"));
    live.write(Live::DOUBLED);
    let back = live.run(7);
    assert_eq!(
        (
            back.status,
            back.body.as_str(),
            back.header("x-rusterpret-prepared")
        ),
        (200, "14", "reused")
    );
}

#[test]
fn command_line_rejects_bad_invocations() {
    for arguments in [
        &["serve", "a", "b"][..],
        &["--port", "x"],
        &["run", "x.rs"],
        &["serve", "x.rs", "--port"],
        &["serve", "x.rs", "--port", "70000"],
        &["serve", "x.rs", "--analysis-limit"],
        &["serve", "x.rs", "--analysis-limit", "0"],
        &["serve", "x.rs", "--analysis-limit", "3601"],
        &["serve", "x.rs", "--analysis-limit", "soon"],
        &["serve", "x.rs", "--port", "0", "--speed", "9"],
    ] {
        let output = Command::new(Live::BINARY)
            .args(arguments)
            .output()
            .expect("rusterpret must start");
        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("usage: rusterpret [serve]"),
            "{arguments:?}"
        );
    }
    let missing = Command::new(Live::BINARY)
        .args(["serve", "does-not-exist.rs"])
        .output()
        .expect("rusterpret must start");
    assert_eq!(missing.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing.stderr)
            .contains("is neither a folder nor a readable .rs file")
    );
    let text = Command::new(Live::BINARY)
        .args(["serve", "Cargo.toml"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("rusterpret must start");
    assert_eq!(text.status.code(), Some(2));

    let live = Live::start("port", Live::DOUBLED);
    let port = live.address.rsplit(':').next().expect("port").to_owned();
    let taken = Command::new(Live::BINARY)
        .arg("serve")
        .arg(&live.file)
        .args(["--port", &port])
        .output()
        .expect("start");
    assert_eq!(taken.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&taken.stderr).contains("cannot serve on 127.0.0.1"));
    let unprepared = live.directory.join("unprepared");
    let early = Command::new(Live::BINARY)
        .arg("serve")
        .arg(&live.file)
        .args(["--port", &port])
        .env("RUSTERPRET_CACHE", &unprepared)
        .output()
        .expect("start");
    assert_eq!(early.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&early.stderr).contains("cannot serve on 127.0.0.1"));
    assert!(
        !unprepared.exists(),
        "the standard library was prepared before the port was tried"
    );
}

#[test]
fn folder_serves_pages_files_and_programs() {
    let live = Live::folder(
        "folder",
        &[
            ("index.rs", Live::EXAMPLE),
            ("calc.rs", Live::DOUBLED),
            ("calc.html", "<p>hidden</p>\n"),
            ("about.html", "<h1>About</h1>\n"),
            ("blog/index.html", "<h1>Blog</h1>\n"),
            ("blog/post.rs", Live::TRIPLED),
            ("assets/site.css", "p {}\n"),
            ("assets/app.js", "export const answer = 42;\n"),
            ("assets/with space.txt", "spaced\n"),
            (".env", "SECRET=1\n"),
            ("assets/.hidden/file.txt", "SECRET=2\n"),
        ],
    );
    let pixel = [0x89, b'P', b'N', b'G', 0x00, 0xFF, 0x0D, 0x0A];
    Live::put(&live.site("assets/pixel.png"), &pixel);
    let outside = live.directory.join("outside.txt");
    fs::write(&outside, "SECRET=3\n").expect("outside file");
    std::os::unix::fs::symlink(&outside, live.site("link.txt")).expect("link");
    std::os::unix::fs::symlink(live.site("calc.rs"), live.site("source.txt")).expect("link");
    let large: Vec<u8> = (0..24 * 1024 * 1024)
        .map(|index| (index % 251) as u8)
        .collect();
    Live::put(&live.site("assets/large.bin"), &large);
    let delivered = live.get("/assets/large.bin");
    assert_eq!(
        (delivered.status, delivered.bytes.len()),
        (200, large.len())
    );
    assert!(delivered.bytes == large, "large file differs");

    let page_policy = "default-src 'self'; frame-ancestors 'none'";
    let strict_policy = "default-src 'none'; frame-ancestors 'none'";
    for (target, body, media, policy) in [
        (
            "/",
            calculator::run().to_string(),
            "text/plain; charset=utf-8",
            strict_policy,
        ),
        (
            "/calc?x=21",
            doubled::run(21).to_string(),
            "text/plain; charset=utf-8",
            strict_policy,
        ),
        (
            "/blog/post?x=5",
            tripled::run(5).to_string(),
            "text/plain; charset=utf-8",
            strict_policy,
        ),
        (
            "/calc.html",
            String::from("<p>hidden</p>\n"),
            "text/html; charset=utf-8",
            page_policy,
        ),
        (
            "/about",
            String::from("<h1>About</h1>\n"),
            "text/html; charset=utf-8",
            page_policy,
        ),
        (
            "/blog/",
            String::from("<h1>Blog</h1>\n"),
            "text/html; charset=utf-8",
            page_policy,
        ),
        (
            "/assets/site.css",
            String::from("p {}\n"),
            "text/css; charset=utf-8",
            strict_policy,
        ),
        (
            "/assets/app.js",
            String::from("export const answer = 42;\n"),
            "text/javascript; charset=utf-8",
            strict_policy,
        ),
        (
            "/assets/with%20space.txt",
            String::from("spaced\n"),
            "text/plain; charset=utf-8",
            strict_policy,
        ),
    ] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, body.as_str()),
            "{target}"
        );
        assert_eq!(reply.header("content-type"), media, "{target}");
        assert_eq!(reply.header("content-security-policy"), policy, "{target}");
    }
    let image = live.get("/assets/pixel.png");
    assert_eq!(
        (image.status, image.header("content-type"), &image.bytes),
        (200, "image/png", &pixel.to_vec())
    );
    assert_eq!(
        live.get("/calc?x=1").header("x-rusterpret-hidden"),
        "calc.html"
    );
    for (target, location) in [
        ("/blog", "/blog/"),
        ("/blog?x=1", "/blog/?x=1"),
        ("//blog", "/blog/"),
        ("///blog?x=1", "/blog/?x=1"),
    ] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.header("location")),
            (301, location),
            "{target}"
        );
    }
    let injected = live.send(b"GET /blog?a\nX-Injected:1 HTTP/1.1\r\n\r\n");
    assert_eq!((injected.status, injected.header("x-injected")), (400, ""));
    Live::put(&live.site("odd\nx-injected:1.rs"), Live::DOUBLED.as_bytes());
    Live::put(&live.site("odd\nx-injected:1.html"), b"<p>hidden</p>\n");
    let odd = live.get("/odd%0Ax-injected:1?x=4");
    assert_eq!(
        (
            odd.status,
            odd.body.as_str(),
            odd.header("x-rusterpret-hidden"),
            odd.header("x-injected")
        ),
        (200, "8", "oddx-injected:1.html", "")
    );
    for (target, hint) in [
        ("/calc.rs", "for example /calc"),
        ("/calc.RS", ""),
        ("/Calc.Rs", ""),
        ("/calc.r%73", ""),
        ("/source.txt", ""),
        ("/blog/post.rs", "for example /blog/post"),
        ("/nothing", "nothing.rs and nothing.html"),
        ("/assets/", "assets/index.rs and assets/index.html"),
        ("/.env", ""),
        ("/%2Eenv", ""),
        ("/assets/.hidden/file.txt", ""),
        ("/link.txt", ""),
        ("/../outside.txt", ""),
        ("/%2e%2e/outside.txt", ""),
        ("/assets/%2e%2e/%2e%2e/outside.txt", ""),
        ("/assets/..%2f..%2foutside.txt", ""),
        ("/a%00b", ""),
        ("/a%5c..%5coutside.txt", ""),
    ] {
        let reply = live.get(target);
        assert_eq!(reply.status, 404, "{target}: {}", reply.body);
        assert!(reply.body.contains(hint), "{target}: {}", reply.body);
        assert!(!reply.body.contains("SECRET"), "{target}: {}", reply.body);
        assert!(!reply.body.contains("pub fn"), "{target}: {}", reply.body);
    }
}

#[test]
fn folder_pages_are_prepared_and_reused_separately() {
    let live = Live::folder(
        "pages",
        &[
            ("index.rs", "pub fn run() -> i32 {\n    1\n}\n"),
            ("index.html", "<p>hidden</p>\n"),
            ("other.rs", "pub fn run() -> i32 {\n    2\n}\n"),
            ("note.html", "<p>first</p>\n"),
        ],
    );
    let check = |target: &str, body: &str, version: &str, prepared: &str| {
        let reply = live.get(target);
        assert_eq!(
            (
                reply.status,
                reply.body.as_str(),
                reply.header("x-rusterpret-version"),
                reply.header("x-rusterpret-prepared")
            ),
            (200, body, version, prepared),
            "{target}"
        );
        reply
    };
    let first = check("/", "1", "1", "fresh");
    assert_eq!(first.header("x-rusterpret-hidden"), "index.html");
    check("/other", "2", "1", "fresh");
    check("/", "1", "1", "reused");
    fs::write(live.site("other.rs"), "pub fn run() -> i32 {\n    3\n}\n").expect("edit");
    check("/other", "3", "2", "fresh");
    check("/", "1", "1", "reused");

    fs::remove_file(live.site("other.rs")).expect("remove");
    assert_eq!(live.get("/other").status, 404);
    fs::write(live.site("other.rs"), "pub fn run() -> i32 {\n    4\n}\n").expect("restore");
    assert_eq!(live.get("/other").body, "4");

    assert_eq!(live.get("/note").body, "<p>first</p>\n");
    fs::write(live.site("note.html"), "<p>second</p>\n").expect("edit");
    assert_eq!(live.get("/note").body, "<p>second</p>\n");

    fs::write(
        live.site("broken.rs"),
        "pub fn run() -> i32 {\n    let wrong: bool = 1;\n    0\n}\n",
    )
    .expect("broken page");
    let broken = live.get("/broken");
    assert_eq!(broken.status, 500, "{}", broken.body);
    assert!(broken.body.contains("broken.rs:2:"), "{}", broken.body);
    let directory = live.directory.display().to_string();
    assert!(!broken.body.contains(&directory), "{}", broken.body);
    check("/", "1", "1", "reused");
}

struct Document(String);

impl Document {
    const NAMES: [&'static str; 3] = ["README.md", "CHANGELOG.md", "BENCHMARKS.md"];
    const LANGUAGES: [&'static str; 5] = ["de", "es", "fr", "tr", "ar"];

    fn read(path: &str) -> Document {
        let location = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
        Document(fs::read_to_string(location).unwrap_or_else(|error| panic!("{path}: {error}")))
    }

    fn shape(&self) -> (Vec<String>, [usize; 3], usize) {
        let mut blocks = Vec::new();
        let mut block: Option<String> = None;
        let mut headings = [0; 3];
        let mut rows = 0;
        for line in self.0.lines() {
            let fence = line.trim_start().starts_with("```");
            match (block.take(), fence) {
                (Some(text), true) => blocks.push(text),
                (Some(text), false) => block = Some(format!("{text}{line}\n")),
                (None, true) => block = Some(format!("{line}\n")),
                (None, false) => {
                    let level = line
                        .chars()
                        .take_while(|character| *character == '#')
                        .count();
                    if (1..=3).contains(&level) && line[level..].starts_with(' ') {
                        headings[level - 1] += 1;
                    }
                    rows += usize::from(line.starts_with('|'));
                }
            }
        }
        (blocks, headings, rows)
    }
}

#[test]
fn documents_and_installer_stay_in_step() {
    for name in Document::NAMES {
        let original = Document::read(name).shape();
        for language in Document::LANGUAGES {
            let path = format!("docs/{language}/{name}");
            let translated = Document::read(&path).shape();
            assert_eq!(
                translated.0, original.0,
                "{path}: code blocks differ from {name}"
            );
            assert_eq!(
                translated.1, original.1,
                "{path}: headings differ from {name}"
            );
            assert_eq!(
                translated.2, original.2,
                "{path}: table rows differ from {name}"
            );
        }
    }
    let translated = Document::LANGUAGES.iter().flat_map(|language| {
        Document::NAMES
            .iter()
            .map(move |name| format!("docs/{language}/{name}"))
    });
    let written = Document::NAMES
        .iter()
        .map(|name| name.to_string())
        .chain([String::from("CONTRIBUTING.md")])
        .chain(translated);
    for path in written {
        let text = Document::read(&path).0;
        let left = text
            .split("{{")
            .skip(1)
            .any(|rest| rest.starts_with(|first: char| first.is_ascii_uppercase()));
        assert!(
            !left,
            "{path}: a placeholder for a number was left in the text"
        );
    }
    let version = env!("CARGO_PKG_VERSION");
    let pinned = Document::read("rust-toolchain.toml").0;
    let channel = pinned
        .lines()
        .find_map(|line| line.strip_prefix("channel = "))
        .expect("channel in rust-toolchain.toml");
    let installer = Document::read("install.sh").0;
    assert!(
        installer.contains(&format!("version=\"{version}\"")),
        "install.sh names another version"
    );
    assert!(
        installer.contains(&format!("toolchain={channel}")),
        "install.sh names another toolchain"
    );
    let readme = Document::read("README.md").0;
    assert!(
        readme.contains(&format!("rusterpret@{version}")),
        "README.md names another version"
    );
    assert!(
        readme.contains(channel.trim_matches('"')),
        "README.md names another toolchain"
    );
}

struct Samples(Vec<Duration>);

impl Samples {
    fn measure(count: usize, mut action: impl FnMut(usize)) -> Samples {
        let timed = |index| {
            let started = Instant::now();
            action(index);
            started.elapsed()
        };
        Samples((0..count).map(timed).collect())
    }

    fn milliseconds(&self, fraction: f64) -> f64 {
        let mut sorted = self.0.clone();
        sorted.sort();
        let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
        sorted[index].as_secs_f64() * 1_000.0
    }

    fn print(&self, label: &str) {
        println!(
            "| {label} | {} | {:.3} | {:.3} | {:.3} | {:.3} |",
            self.0.len(),
            self.milliseconds(0.0),
            self.milliseconds(0.5),
            self.milliseconds(0.95),
            self.milliseconds(1.0)
        );
    }
}

struct Benchmark;

impl Benchmark {
    const TYPE_ERROR: &'static str =
        "pub fn run(x: i32) -> i32 {\n    let wrong: bool = x * 2;\n    wrong\n}\n";
    const RUNAWAY: &'static str = "fn slow(n: i32) -> i32 {\n    if n < 2 { n } else { slow(n - 1) + slow(n - 2) }\n}\n\npub fn run(x: i32) -> i32 {\n    slow(x + 33)\n}\n";

    fn memory(live: &Live) -> u64 {
        Tree::of(live).server
    }

    const INPUT: i32 = 39;
    const WARMING: Duration = Duration::from_millis(300);

    fn warmed(count: usize, mut action: impl FnMut()) -> Samples {
        let started = Instant::now();
        while started.elapsed() < Self::WARMING {
            action();
        }
        Samples::measure(count, |_| action())
    }

    fn workload(
        name: &str,
        lines: usize,
        request: impl Fn() -> Reply,
        native: impl Fn() -> String,
    ) {
        let first = request();
        assert_eq!(
            (first.status, first.body.as_str()),
            (200, native().as_str()),
            "{name}"
        );
        let steps = first.header("x-rusterpret-steps").to_owned();
        let interpreted = Self::warmed(2_000, || assert_eq!(request().status, 200));
        let compiled = Self::warmed(2_000, || {
            black_box(native());
        });
        println!(
            "| {name} | {lines} | {steps} | {:.3} | {:.3} | {:.2} | {:.2} |",
            interpreted.milliseconds(0.5),
            interpreted.milliseconds(0.95),
            compiled.milliseconds(0.5) * 1_000.0,
            compiled.milliseconds(0.95) * 1_000.0
        );
    }

    fn page(live: &Live, name: &str, source: &str, native: fn(i32) -> String) {
        live.write(source);
        Self::workload(
            name,
            source.lines().count(),
            || live.run(Self::INPUT),
            || native(black_box(Self::INPUT)),
        );
    }

    fn workloads() {
        println!();
        println!(
            "| program | lines | steps per request | request median ms | request p95 ms | native median us | native p95 us |"
        );
        println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: |");
        let live = Live::start("bench-programs", Live::DOUBLED);
        let x = Self::INPUT;
        Self::workload(
            "doubled.rs",
            Live::DOUBLED.lines().count(),
            || live.run(x),
            || doubled::run(black_box(x)).to_string(),
        );
        Self::page(&live, "numbers.rs", Live::NUMBERS, numbers::run);
        Self::page(&live, "shapes.rs", Live::SHAPES, shapes::run);
        Self::page(&live, "collections.rs", Live::COLLECTIONS, collections::run);
        Self::page(
            &live,
            "abstractions.rs",
            Live::ABSTRACTIONS,
            abstractions::run,
        );
        Self::page(&live, "system.rs", Live::SYSTEM, system::run);
        Self::page(&live, "waiting.rs", Live::WAITING, waiting::run);
        Self::page(&live, "details.rs", Live::DETAILS, details::run);
        Self::page(&live, "math.rs", Live::MATH, math::run);
        Self::page(&live, "integers.rs", Live::INTEGERS, integers::run);
        let records = Self::records("bench-records");
        Self::workload(
            "vorgaenge.rs with records.rs",
            Live::RECORDS_PAGE.lines().count() + Live::RECORDS.lines().count(),
            || records.get("/vorgaenge?status=offen"),
            || vorgaenge::run(black_box("offen")),
        );
    }

    fn records(name: &str) -> Live {
        Live::folder(
            name,
            &[
                ("vorgaenge.rs", Live::RECORDS_PAGE),
                ("records.rs", Live::RECORDS),
            ],
        )
    }

    fn module() -> Samples {
        let live = Self::records("bench-module");
        let variant = format!("{}\n", Live::RECORDS);
        assert_eq!(live.get("/vorgaenge?status=offen").status, 200);
        Samples::measure(300, |round| {
            let content = if round % 2 == 0 {
                variant.as_str()
            } else {
                Live::RECORDS
            };
            fs::write(live.site("records.rs"), content).expect("module file");
            let reply = live.get("/vorgaenge?status=offen");
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-prepared")),
                (200, "fresh")
            );
        })
    }

    fn preparation(live: &Live, source: &str, status: u16, rounds: usize) -> Samples {
        let variant = format!("{source}\n");
        live.write(&variant);
        assert_eq!(live.run(7).status, status);
        Samples::measure(rounds, |round| {
            live.write(if round % 2 == 0 { source } else { &variant });
            let reply = live.run(7);
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-prepared")),
                (status, "fresh")
            );
        })
    }

    fn run() {
        println!("| measurement | samples | min ms | median ms | p95 ms | max ms |");
        println!("| --- | ---: | ---: | ---: | ---: | ---: |");

        let mut startup = Vec::new();
        let mut first = Vec::new();
        for _ in 0..20 {
            let started = Instant::now();
            let live = Live::start("bench-cold", Live::DOUBLED);
            startup.push(started.elapsed());
            let started = Instant::now();
            assert_eq!(live.run(7).body, "14");
            first.push(started.elapsed());
        }
        Samples(startup).print("process start until the port is open");
        Samples(first).print("first request of a fresh process (includes first preparation)");

        let live = Live::start("bench", Live::DOUBLED);
        assert_eq!(live.run(7).body, "14");
        let reused = Samples::measure(5_000, |_| assert_eq!(live.run(7).body, "14"));
        reused.print("request on a reused version, 7-line program, x=7");

        Self::preparation(&live, Live::DOUBLED, 200, 300)
            .print("request after an edit, 7-line program");
        Self::preparation(&live, Live::SCOPE, 200, 300)
            .print("request after an edit, 59-line program");
        Self::preparation(&live, Self::TYPE_ERROR, 500, 300)
            .print("request after an edit, type error (diagnostic)");

        live.write(Live::FIB);
        let warm = live.run(27);
        assert_eq!(warm.body, fib::run(27).to_string());
        let steps: f64 = warm
            .header("x-rusterpret-steps")
            .parse()
            .expect("step count");
        let interpreted = Samples::measure(30, |_| assert_eq!(live.run(27).status, 200));
        interpreted.print("request fib(27) interpreted");
        let native = Self::warmed(300, || {
            black_box(fib::run(black_box(27)));
        });
        native.print("fib(27) native Rust, same file, in process, after 300 ms of warming");

        live.write(Self::RUNAWAY);
        let runaway = Samples::measure(10, |_| assert_eq!(live.run(7).status, 500));
        runaway.print("request stopped by the step limit (100,000,000 steps)");

        Self::preparation(&live, Live::ABSTRACTIONS, 200, 300)
            .print("request after an edit, 196-line program");
        Self::module().print("request after an edit of a module, page and module of 101 lines");

        live.write(Live::DOUBLED);
        assert_eq!(live.run(7).body, "14");
        let before = Self::memory(&live);
        let rounds = 2_000;
        Self::preparation(&live, Live::SCOPE, 200, rounds);
        let after = Self::memory(&live);

        let pure = (interpreted.milliseconds(0.5) - reused.milliseconds(0.5)) / 1_000.0;
        println!();
        println!(
            "requests per second, one client, reused version: {:.0}",
            1_000.0 / reused.milliseconds(0.5)
        );
        println!("fib(27) steps per request: {steps:.0}");
        println!(
            "interpreter speed: {:.1} million steps per second",
            steps / pure / 1e6
        );
        println!(
            "slowdown against native Rust for fib(27): {:.0}x",
            pure * 1_000.0 / native.milliseconds(0.5)
        );
        println!(
            "resident memory before {rounds} further preparations: {:.1} MiB",
            before as f64 / 1024.0
        );
        println!(
            "resident memory after {rounds} further preparations: {:.1} MiB",
            after as f64 / 1024.0
        );
        println!(
            "memory growth per preparation: {:.2} KiB",
            (after as f64 - before as f64) / rounds as f64
        );
        drop(live);
        Self::workloads();
    }
}

#[test]
#[ignore = "benchmark: run with `cargo test --release --test acceptance benchmark -- --ignored --nocapture`"]
fn benchmark() {
    Benchmark::run();
}

struct Tree {
    server: u64,
    analysers: Vec<u64>,
    anonymous: Option<u64>,
}

impl Tree {
    fn resident(process: &str) -> u64 {
        let output = Command::new("ps")
            .args(["-o", "rss=", "-p", process])
            .output()
            .expect("ps must run");
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse()
            .unwrap_or(0)
    }

    fn anonymous(process: &str) -> Option<u64> {
        fs::read_to_string(format!("/proc/{process}/smaps_rollup"))
            .ok()?
            .lines()
            .find_map(|line| line.strip_prefix("Anonymous:"))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    }

    fn of(live: &Live) -> Tree {
        let server = live.child.id().to_string();
        let analysers = live.analysers();
        Tree {
            server: Self::resident(&server),
            analysers: analysers
                .iter()
                .map(|process| Self::resident(process))
                .collect(),
            anonymous: analysers
                .iter()
                .chain([&server])
                .map(|process| Self::anonymous(process))
                .sum(),
        }
    }

    fn print(&self, preparations: usize, clients: usize) {
        let mebibytes = |kibibytes: u64| kibibytes as f64 / 1024.0;
        let each: Vec<String> = self
            .analysers
            .iter()
            .map(|size| format!("{:.1}", mebibytes(*size)))
            .collect();
        println!(
            "| {preparations} | {clients} | {:.1} | {} | {} | {:.1} | {} |",
            mebibytes(self.server),
            self.analysers.len(),
            each.join(", "),
            mebibytes(self.server + self.analysers.iter().sum::<u64>()),
            self.anonymous
                .map_or(String::from("-"), |size| format!("{:.1}", mebibytes(size)))
        );
    }
}

struct Busy(Vec<Child>);

impl Busy {
    const LOOP: &'static str = "while kill -0 $PPID 2>/dev/null; do i=0; while [ $i -lt 20000 ]; do i=$((i+1)); done; done";

    fn start() -> Busy {
        let processors = thread::available_parallelism().map_or(1, |count| count.get());
        Busy(
            (0..processors)
                .map(|_| {
                    Command::new("sh")
                        .args(["-c", Self::LOOP])
                        .spawn()
                        .expect("sh must run")
                })
                .collect(),
        )
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct Endurance;

impl Endurance {
    const SOURCE: &'static str = Live::ABSTRACTIONS;
    const CLIENTS: usize = 4;

    fn site(name: &str) -> Live {
        let pages: Vec<String> = (0..Self::CLIENTS)
            .map(|page| format!("p{page}.rs"))
            .collect();
        let files: Vec<(&str, &str)> = pages
            .iter()
            .map(|page| (page.as_str(), Self::SOURCE))
            .collect();
        Live::folder(name, &files)
    }

    fn edit(live: &Live, page: usize, mark: usize) -> Duration {
        fs::write(
            live.site(&format!("p{page}.rs")),
            format!("{}\n// {mark}\n", Self::SOURCE),
        )
        .expect("edit");
        let started = Instant::now();
        let reply = live.get(&format!("/p{page}?x=7"));
        let taken = started.elapsed();
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-prepared")),
            (200, "fresh"),
            "{}",
            reply.body
        );
        taken
    }

    fn edits(live: &Live, clients: usize, from: usize, rounds: usize) -> Samples {
        Samples(thread::scope(|scope| {
            let clients: Vec<_> = (0..clients)
                .map(|page| {
                    scope.spawn(move || {
                        (0..rounds)
                            .map(|round| Self::edit(live, page, from + round))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            clients
                .into_iter()
                .flat_map(|client| client.join().expect("client"))
                .collect()
        }))
    }

    fn trend(clients: usize, blocks: usize, rounds: usize) {
        let live = Self::site("endurance-trend");
        Tree::of(&live).print(0, clients);
        Self::edits(&live, clients, 0, 1);
        Tree::of(&live).print(clients, clients);
        for block in 0..blocks {
            Self::edits(&live, clients, 1 + block * rounds, rounds);
            Tree::of(&live).print(clients * (1 + (block + 1) * rounds), clients);
        }
    }

    fn run() {
        let lines = Self::SOURCE.lines().count();
        println!("| measurement | samples | min ms | median ms | p95 ms | max ms |");
        println!("| --- | ---: | ---: | ---: | ---: | ---: |");
        let cold = (0..20)
            .map(|_| Self::edit(&Self::site("endurance-cold"), 0, 0))
            .collect();
        Samples(cold).print(&format!(
            "first preparation of a fresh analysis process, {lines}-line program"
        ));
        let live = Self::site("endurance-times");
        Self::edits(&live, Self::CLIENTS, 0, 1);
        Self::edits(&live, 1, 1, 300).print("preparation, one client, quiet machine");
        Self::edits(&live, Self::CLIENTS, 301, 300)
            .print("preparation, four clients on four pages, quiet machine");
        {
            let _busy = Busy::start();
            Self::edits(&live, 1, 601, 300).print("preparation, one client, every processor busy");
            Self::edits(&live, Self::CLIENTS, 901, 300)
                .print("preparation, four clients on four pages, every processor busy");
        }
        drop(live);
        println!();
        println!(
            "| preparations | clients | server MiB | analysis processes | each MiB | sum MiB | anonymous MiB |"
        );
        println!("| ---: | ---: | ---: | ---: | --- | ---: | ---: |");
        Self::trend(1, 5, 1_000);
        Self::trend(Self::CLIENTS, 5, 1_000);
    }
}

#[test]
#[ignore = "measurement: run with `cargo test --release --test acceptance endurance -- --ignored --nocapture`"]
fn endurance() {
    Endurance::run();
}
