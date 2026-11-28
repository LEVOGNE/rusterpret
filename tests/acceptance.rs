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
use std::time::{Duration, Instant};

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

    fn next(&self, page: &str) -> Held {
        let held = self
            .held
            .lock()
            .expect("gate")
            .recv_timeout(Self::PATIENCE)
            .expect("an analysis must reach the gate");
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
    const HTML: &'static str = "text/html; charset=utf-8";

    fn start(name: &str, source: &str) -> Live {
        let directory = Self::directory(name);
        let file = directory.join("live.rs");
        fs::write(&file, source).expect("source file");
        let mut command = Command::new(Self::BINARY);
        command.arg("serve").arg(&file).args(["--port", "0"]);
        Self::launch(command, directory, file)
    }

    fn folder(name: &str, files: &[(&str, &str)]) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Command::new(Self::BINARY);
        command.current_dir(&site).args(["--port", "0"]);
        Self::launch(command, directory, site.join("index.rs"))
    }

    fn gated(name: &str, files: &[(&str, &str)], gate: &Gate) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Command::new(Self::BINARY);
        command
            .current_dir(&site)
            .args(["--port", "0"])
            .env("RUSTERPRET_GATE", &gate.address);
        Self::launch(command, directory, site.join("index.rs"))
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
        let changed = |path: &str| fs::metadata(path).and_then(|data| data.modified()).ok();
        assert!(
            changed(Self::BINARY) >= changed(Self::PROGRAM),
            "the rusterpret binary is older than src/main.rs: cargo did not rebuild it"
        );
        let mut child = command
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

    fn native(function: fn(i32) -> i32, x: i32) -> Option<i32> {
        panic::catch_unwind(|| function(x)).ok()
    }

    fn agrees(&self, function: fn(i32) -> i32, x: i32) {
        let reply = self.run(x);
        match Self::native(function, x) {
            Some(expected) => {
                assert_eq!(reply.status, 200, "x={x}: {}", reply.body);
                assert_eq!(reply.body, expected.to_string(), "x={x}");
            }
            None => {
                assert_eq!(
                    reply.status, 500,
                    "x={x}: native Rust overflowed, rusterpret answered {}",
                    reply.body
                );
                assert!(reply.body.contains("i32 overflow"), "x={x}: {}", reply.body);
            }
        }
    }

    fn agrees_on_text(&self, function: fn(i32) -> String, x: i32) {
        let reply = self.run(x);
        match panic::catch_unwind(|| function(x)).ok() {
            Some(expected) => {
                assert_eq!(
                    (reply.status, reply.header("content-type")),
                    (200, Self::HTML),
                    "x={x}: {}",
                    reply.body
                );
                assert_eq!(reply.body, expected, "x={x}");
            }
            None => {
                assert_eq!(reply.status, 500, "x={x}: {}", reply.body);
                assert!(reply.body.contains("i32 overflow"), "x={x}: {}", reply.body);
            }
        }
    }

    fn agrees_on_samples(&self, function: fn(i32) -> i32) {
        assert_eq!(
            Self::native(|x| x + 1, i32::MAX),
            None,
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
    for target in ["/", "/run", "/?x=5", "/?other=1"] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, expected.as_str()),
            "{target}"
        );
    }
    assert_eq!(live.get("/?x=abc").status, 400);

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
    assert_eq!(Live::native(tripled::run, 7), Some(21));
    assert_eq!(Live::native(tripled::run, 8), Some(24));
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
        assert_eq!(Live::native(scope::run, x), Some(expected), "x={x}");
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
        grown
            .body
            .contains("memory limit of 64 MiB for text and tuples exceeded"),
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
        assert_eq!(Live::native(extras::run, x), Some(expected), "x={x}");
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
    assert_eq!(Live::native(pair::run, 21), Some(21));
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
        assert_eq!(Live::native(pair_flag::run, x), Some(expected), "x={x}");
        let reply = live.run(x);
        assert_eq!(
            (reply.status, reply.body),
            (200, expected.to_string()),
            "x={x}"
        );
    }
    live.agrees_on_samples(pair_flag::run);

    live.write(Live::PAIR_OVERFLOW);
    assert_eq!(Live::native(pair_overflow::run, i32::MAX), None);
    let overflow = live.run(i32::MAX);
    assert_eq!(overflow.status, 500, "{}", overflow.body);
    assert_eq!(
        overflow.body,
        "rusterpret: runtime error in `next`: i32 overflow: 2147483647 + 1 does not fit in i32"
    );
    assert_eq!(Live::native(pair_overflow::run, 41), Some(42));
    assert_eq!(live.run(41).body, "42");
    live.agrees_on_samples(pair_overflow::run);

    live.write(Live::PAIR_SHAPES);
    live.agrees_on_samples(pair_shapes::run);
}

#[test]
fn rust_outside_the_scope_is_reported() {
    let live = Live::start("unsupported", Live::DOUBLED);
    let cases = [
        (
            "pub fn run(x: i32) -> i32 {\n    x / 2\n}\n",
            "line 2, column 5: division (`/`)",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    x % 2\n}\n",
            "line 2, column 5: remainder (`%`)",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    -x\n}\n",
            "line 2, column 5: negation (`-x`)",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    x << 1\n}\n",
            "line 2, column 5: shift operators (`<<`, `>>`)",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    x & 1\n}\n",
            "operators `&`, `|` and `^`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let no = !(x < 0);\n    if no { 1 } else { 0 }\n}\n",
            "operator `!`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let big = x as i64;\n    (big + 1) as i32\n}\n",
            "type `i64`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let small: u8 = 1;\n    if small == 1 { x } else { 0 }\n}\n",
            "type `u8`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let all = [x, 1];\n    all[0]\n}\n",
            "line 3, column 5: indexing",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let pair = (x, 1);\n    let first = &pair.0;\n    *first\n}\n",
            "line 3, column 17: references to a part of a value",
        ),
        (
            "pub fn run(x: i32) -> String {\n    format!(\"{x:>5}\")\n}\n",
            "line 2, column 5: `format!` with format options such as width, precision, alignment or `+`",
        ),
        (
            "pub fn run(x: i32) -> String {\n    format!(\"{x:?}\")\n}\n",
            "line 2, column 5: formatting other than `{}`",
        ),
        (
            "pub fn run(x: i32) -> String {\n    let text = x.to_string();\n    format!(\"{}\", text.len())\n}\n",
            "type `usize`",
        ),
        (
            "struct Point {\n    x: i32,\n}\n\npub fn run(x: i32) -> i32 {\n    Point { x }.x\n}\n",
            "line 1, column 1: a struct",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    println!(\"{x}\");\n    x\n}\n",
            "line 2, column 5: macro `println!`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    assert!(x > 0);\n    x\n}\n",
            "line 2, column 5: macro `assert!`",
        ),
        (
            "static BASE: i32 = 5;\n\npub fn run(x: i32) -> i32 {\n    x + BASE\n}\n",
            "line 1, column 1: a static",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let mut sum = 0;\n    for i in 0..x {\n        sum = sum + i;\n    }\n    sum\n}\n",
            "`for` loop",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    x.abs()\n}\n",
            "call to `core::num::<impl i32>::abs`",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    let add = |y: i32| y + 1;\n    add(x)\n}\n",
            "a closure",
        ),
        (
            "fn same<T>(value: T) -> T {\n    value\n}\n\npub fn run(x: i32) -> i32 {\n    same(x)\n}\n",
            "type `T`",
        ),
        (
            "pub fn start(x: i32) -> i32 {\n    x\n}\n",
            "the entry point `pub fn run()` or `pub fn run(x: i32)` returning `i32`, `String` or `&'static str` is missing",
        ),
        (
            "pub fn run(x: bool) -> i32 {\n    if x { 1 } else { 0 }\n}\n",
            "the entry point must be `pub fn run()` or `pub fn run(x: i32)` returning `i32`, `String` or `&'static str`",
        ),
        (
            "fn run(x: i32) -> i32 {\n    x\n}\n",
            "the entry point must be `pub fn run()` or `pub fn run(x: i32)` returning `i32`, `String` or `&'static str`",
        ),
        (
            "pub fn run(x: i32, y: i32) -> i32 {\n    x + y\n}\n",
            "the entry point must be `pub fn run()` or `pub fn run(x: i32)` returning `i32`, `String` or `&'static str`",
        ),
    ];
    for (source, expected) in cases {
        live.rejects(source, expected);
    }
    for (expression, expected) in [
        ("x / 2", "division (`/`)"),
        ("x % 2", "remainder (`%`)"),
        ("-x", "negation (`-x`)"),
        ("x << 1", "shift operators (`<<`, `>>`)"),
        ("{ println!(\"{x}\"); x }", "macro `println!`"),
        ("{ assert!(x > 0); x }", "macro `assert!`"),
    ] {
        let source = format!("pub fn run(x: i32) -> i32 {{\n    {expression}\n}}\n");
        let reply = live.rejects(&source, expected);
        assert_eq!(reply.body.matches("line ").count(), 1, "{}", reply.body);
    }
    live.write(Live::DOUBLED);
    assert_eq!(live.run(7).body, "14");
}

#[test]
fn second_source_file_is_refused() {
    let live = Live::start("single", Live::DOUBLED);
    fs::write(
        live.directory.join("other.rs"),
        "pub fn twice(x: i32) -> i32 {\n    x * 2\n}\n",
    )
    .expect("second file");
    for source in [
        "mod other;\n\npub fn run(x: i32) -> i32 {\n    other::twice(x)\n}\n",
        "include!(\"other.rs\");\n\npub fn run(x: i32) -> i32 {\n    twice(x)\n}\n",
    ] {
        live.write(source);
        let reply = live.run(7);
        assert_eq!(reply.status, 500, "{}", reply.body);
        assert!(
            reply.body.contains(concat!(
                "rusterpret ",
                env!("CARGO_PKG_VERSION"),
                " reads exactly one source file"
            )),
            "{}",
            reply.body
        );
    }
    live.write("mod inner {\n    pub fn twice(x: i32) -> i32 {\n        x * 2\n    }\n}\n\npub fn run(x: i32) -> i32 {\n    inner::twice(x)\n}\n");
    let reply = live.run(7);
    assert_eq!(reply.status, 501, "{}", reply.body);
    assert!(
        reply.body.contains("line 1, column 1: a module"),
        "{}",
        reply.body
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
            "runtime error in `slow`: step limit of 10000000 exceeded",
        ),
        (
            "pub fn run(x: i32) -> i32 {\n    loop {\n        if x == 1 { return 1; }\n    }\n}\n",
            "runtime error in `run`: step limit of 10000000 exceeded",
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
    let reply = live.run(2_000_000_000);
    assert_eq!(reply.status, 500);
    assert_eq!(reply.header("x-rusterpret-error"), "runtime");
    assert_eq!(
        reply.body,
        "rusterpret: runtime error in `double`: i32 overflow: 2000000000 * 2 does not fit in i32"
    );
    live.write("pub fn run(x: i32) -> i32 {\n    let low = x - 1;\n    low + 2147483647\n}\n");
    assert_eq!(
        live.run(i32::MIN).body,
        "rusterpret: runtime error in `run`: i32 overflow: -2147483648 - 1 does not fit in i32"
    );
    assert_eq!(
        live.run(2).body,
        "rusterpret: runtime error in `run`: i32 overflow: 1 + 2147483647 does not fit in i32"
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
    for (target, location) in [("/blog", "/blog/"), ("/blog?x=1", "/blog/?x=1")] {
        let reply = live.get(target);
        assert_eq!(
            (reply.status, reply.header("location")),
            (301, location),
            "{target}"
        );
    }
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
        let process = live.child.id().to_string();
        let output = Command::new("ps")
            .args(["-o", "rss=", "-p", &process])
            .output()
            .expect("ps must run");
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse()
            .expect("resident set size")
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
        let native = Samples::measure(30, |_| {
            black_box(fib::run(black_box(27)));
        });
        native.print("fib(27) native Rust, same file, in process");

        live.write(Self::RUNAWAY);
        let runaway = Samples::measure(10, |_| assert_eq!(live.run(7).status, 500));
        runaway.print("request stopped by the step limit (10,000,000 steps)");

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
    }
}

#[test]
#[ignore = "benchmark: run with `cargo test --release --test acceptance benchmark -- --ignored --nocapture`"]
fn benchmark() {
    Benchmark::run();
}
