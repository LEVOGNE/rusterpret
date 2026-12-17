#![feature(f16, f128)]

use std::fs;
use std::hint::black_box;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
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

#[path = "programs/total.rs"]
mod total;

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
#[path = "programs/calls.rs"]
mod calls;

#[allow(clippy::all)]
#[path = "programs/forms.rs"]
mod forms;

#[path = "../examples/formular/vorgang.rs"]
mod vorgang;

#[path = "programs/form.rs"]
mod form;

#[allow(clippy::all)]
#[path = "programs/unwinding.rs"]
mod unwinding;

#[path = "programs/pointers.rs"]
mod pointers;

#[path = "programs/callers.rs"]
mod callers;

#[path = "programs/text.rs"]
mod text;

#[path = "programs/lanes.rs"]
mod lanes;

#[path = "programs/instant.rs"]
mod instant;

#[path = "../examples/vorgaenge/vorgaenge.rs"]
mod vorgaenge;

#[allow(dead_code)]
#[path = "../examples/ablage/vorgaenge.rs"]
mod ablage;

#[allow(dead_code)]
#[path = "../examples/playground/index.rs"]
mod playground;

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

struct Said {
    lines: Arc<Mutex<Vec<String>>>,
    reader: thread::JoinHandle<()>,
}

impl Said {
    fn of(stream: impl Read + Send + 'static) -> Said {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&lines);
        let reader = thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(line);
            }
        });
        Said { lines, reader }
    }

    fn shown(&self) -> String {
        let deadline = Instant::now() + Duration::from_secs(2);
        while !self.reader.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        self.lines
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .join("\n")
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

    fn within(&self, patience: Duration) -> Option<Held> {
        self.held.lock().expect("gate").recv_timeout(patience).ok()
    }

    fn waved<T: Send>(&self, work: impl FnOnce() -> T + Send) -> T {
        thread::scope(|scope| {
            let done = scope.spawn(work);
            while !done.is_finished() {
                if let Some(held) = self.within(Duration::from_millis(20)) {
                    held.release();
                }
            }
            done.join().expect("the work behind the gate")
        })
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
    record: Arc<Mutex<Vec<String>>>,
    answered: Mutex<usize>,
    errors: Said,
}

impl Live {
    const BINARY: &'static str = env!("CARGO_BIN_EXE_rusterpret");
    const LATE: &'static str = "RUSTERPRET_TEST_LATE_LOG";
    const BEHIND: Duration = Duration::from_secs(20);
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
    const POINTERS: &'static str = include_str!("programs/pointers.rs");
    const CALLERS: &'static str = include_str!("programs/callers.rs");
    const TEXT: &'static str = include_str!("programs/text.rs");
    const LANES: &'static str = include_str!("programs/lanes.rs");
    const INSTANT: &'static str = include_str!("programs/instant.rs");
    const PRINTING: &'static str = include_str!("programs/printing.rs");
    const PROCESS: &'static str = include_str!("programs/process.rs");
    const ALLOCATOR: &'static str = include_str!("programs/allocator.rs");
    const EXIT: &'static str = include_str!("programs/exit.rs");
    const PLACES: &'static str = include_str!("programs/places.rs");
    const RECORDS_PAGE: &'static str = include_str!("../examples/vorgaenge/vorgaenge.rs");
    const RECORDS: &'static str = include_str!("../examples/vorgaenge/records.rs");
    const ARITHMETIC: &'static str = include_str!("programs/arithmetic.rs");
    const CALLS: &'static str = include_str!("programs/calls.rs");
    const FORMS: &'static str = include_str!("programs/forms.rs");
    const BOUNDARY: &'static str = include_str!("programs/boundary.rs");
    const VORGANG: &'static str = include_str!("../examples/formular/vorgang.rs");
    const FORM: &'static str = include_str!("programs/form.rs");
    const ABLAGE: &'static str = include_str!("../examples/ablage/vorgaenge.rs");
    const SPEICHER: &'static str = include_str!("../examples/ablage/speicher.rs");
    const FILES: &'static str = include_str!("programs/files.rs");
    const BORDER: &'static str = include_str!("programs/border.rs");
    const FORM_TYPE: &'static str = "application/x-www-form-urlencoded";
    const HTML: &'static str = "text/html; charset=utf-8";
    const CACHE: &'static str = concat!(env!("CARGO_TARGET_TMPDIR"), "/cache");
    const TOKEN: &'static str = "acceptance-token";
    const MARK: &'static str = "RUSTERPRET_MARK";

    fn start(name: &str, source: &str) -> Live {
        let directory = Self::directory(name);
        let file = directory.join("live.rs");
        fs::write(&file, source).expect("source file");
        let mut command = Self::server();
        command.arg("serve").arg(&file).args(["--port", "0"]);
        Self::launch(command, directory, file)
    }

    fn folder(name: &str, files: &[(&str, &str)]) -> Live {
        Self::folder_with(name, files, &["--port", "0"])
    }

    fn folder_with(name: &str, files: &[(&str, &str)], options: &[&str]) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Self::server();
        command.current_dir(&site).args(options);
        Self::launch(command, directory, site.join("index.rs"))
    }

    fn interface(name: &str, files: &[(&str, &str)]) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Self::server();
        command
            .current_dir(&site)
            .args(["--port", "0", "--api"])
            .env("RUSTERPRET_TOKEN", Self::TOKEN);
        Self::launch(command, directory, site.join("index.rs"))
    }

    fn post(&self, path: &str, headers: &[(&str, &str)], body: &[u8]) -> Reply {
        let mut head = format!("POST {path} HTTP/1.1\r\nContent-Length: {}\r\n", body.len());
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        self.send(&[head.as_bytes(), body].concat())
    }

    fn api(&self, operation: &str, arguments: &str) -> Reply {
        let token = format!("Bearer {}", Self::TOKEN);
        self.post(
            &format!("/.rusterpret/api/{operation}"),
            &[
                ("Host", &self.address),
                ("Authorization", &token),
                ("Content-Type", "application/json"),
            ],
            arguments.as_bytes(),
        )
    }

    fn mcp(&self, headers: &[(&str, &str)], message: &str) -> Reply {
        let token = format!("Bearer {}", Self::TOKEN);
        let fixed = [
            ("Host", self.address.as_str()),
            ("Authorization", token.as_str()),
            ("Content-Type", "application/json"),
            ("Accept", "application/json, text/event-stream"),
        ];
        self.post(
            "/.rusterpret/mcp",
            &[&fixed[..], headers].concat(),
            message.as_bytes(),
        )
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
        Self::watched(name, files, gate, options, false)
    }

    fn reading(name: &str, files: &[(&str, &str)], gate: &Gate) -> Live {
        Self::watched(name, files, gate, &["--port", "0", "--api"], true)
    }

    fn watched(
        name: &str,
        files: &[(&str, &str)],
        gate: &Gate,
        options: &[&str],
        reads: bool,
    ) -> Live {
        let directory = Self::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Self::put(&site.join(path), content.as_bytes());
        }
        let mut command = Self::server();
        command
            .current_dir(&site)
            .args(options)
            .env("RUSTERPRET_GATE", &gate.address)
            .env("RUSTERPRET_TOKEN", Self::TOKEN);
        if reads {
            command.env("RUSTERPRET_GATE_READS", "1");
        }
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
        let parent = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(&parent).expect("the folder of the tests");
        let directory = parent.join(format!("rusterpret-{}-{name}", std::process::id()));
        if let Err(error) = fs::create_dir(&directory) {
            panic!(
                "the folder {name} of a test: {error}; two tests running at the same time may not share a name"
            );
        }
        directory
    }

    fn put(path: &std::path::Path, content: &[u8]) {
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, content).expect("file");
    }

    fn site(&self, path: &str) -> PathBuf {
        self.directory.join("site").join(path)
    }

    fn submit(&self, path: &str, body: &str) -> Reply {
        self.post(
            path,
            &[("Host", &self.address), ("Content-Type", Self::FORM_TYPE)],
            body.as_bytes(),
        )
    }

    fn answers(reply: &Reply, (status, location, body): (u16, Option<String>, String), case: &str) {
        assert_eq!(reply.status, status, "{case}: {}", reply.body);
        assert_eq!(
            reply.header("location"),
            location.as_deref().unwrap_or(""),
            "{case}"
        );
        assert_eq!(reply.header("content-type"), Self::HTML, "{case}");
        assert_eq!(reply.body, body, "{case}");
    }

    fn cut(&self, raw: &[u8]) -> Reply {
        let mut stream = TcpStream::connect(&self.address).expect("connection to rusterpret");
        stream
            .set_read_timeout(Some(Duration::from_secs(60)))
            .expect("read timeout");
        let _ = stream.write_all(raw);
        let _ = stream.shutdown(Shutdown::Write);
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        Reply::parse(&bytes)
    }

    fn launch(mut command: Command, directory: PathBuf, file: PathBuf) -> Live {
        command.env("RUSTERPRET_TETHER", "1");
        Self::attach(command, directory, file)
    }

    fn plain(name: &str, source: &str) -> Live {
        let directory = Self::directory(name);
        let file = directory.join("live.rs");
        fs::write(&file, source).expect("source file");
        let mut command = Self::server();
        command
            .arg("serve")
            .arg(&file)
            .args(["--port", "0"])
            .env_remove(Self::MARK);
        Self::launch(command, directory, file)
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
        let mut command = match std::env::var_os("RUSTERPRET_BINARY") {
            Some(other) => Command::new(other),
            None => {
                let changed = |path: &str| fs::metadata(path).and_then(|data| data.modified()).ok();
                assert!(
                    changed(Self::BINARY) >= changed(Self::PROGRAM),
                    "the rusterpret binary is older than src/main.rs: cargo did not rebuild it"
                );
                Command::new(Self::BINARY)
            }
        };
        for (name, _) in std::env::vars_os() {
            let inherited = name.to_str().is_some_and(|name| {
                (name == "CARGO" || name.starts_with("CARGO_")) && name != "CARGO_HOME"
            });
            if inherited || name == "OUT_DIR" {
                command.env_remove(name);
            }
        }
        command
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
        command.env("RUSTERPRET_PROBE", "visible");
        let decided = command.get_envs().any(|(name, _)| name == Self::MARK)
            || std::env::args().any(|argument| argument == "--ignored");
        if !decided {
            command.env(Self::MARK, "1");
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("rusterpret must start");
        let errors = Said::of(child.stderr.take().expect("piped stderr"));
        let mut output = BufReader::new(child.stdout.take().expect("piped stdout"));
        let mut address = String::new();
        let mut started = Vec::new();
        while address.is_empty() {
            let mut line = String::new();
            if output.read_line(&mut line).expect("startup output") == 0 {
                let status = child.wait().expect("the end of the server");
                panic!(
                    "rusterpret ended during startup with {status}\nits standard output:\n{}\nits standard error:\n{}",
                    started.join("\n"),
                    errors.shown()
                );
            }
            if let Some(rest) = line.trim().strip_prefix("http://") {
                address = rest.split('/').next().unwrap_or(rest).to_owned();
            }
            started.push(line.trim_end().to_owned());
        }
        let (sender, receiver) = mpsc::channel();
        let record = Arc::new(Mutex::new(started));
        let kept = Arc::clone(&record);
        let late = std::env::var(Self::LATE)
            .ok()
            .and_then(|pause| pause.parse().ok())
            .map(Duration::from_millis);
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if let Some(pause) = late {
                    thread::sleep(pause);
                }
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(line.clone());
                let _ = sender.send(line);
            }
        });
        Live {
            child,
            address,
            directory,
            file,
            log: Mutex::new(receiver),
            record,
            answered: Mutex::new(0),
            errors,
        }
    }

    fn noted(line: &str) -> bool {
        line.split(" -> ").skip(1).any(|rest| {
            let status = rest.as_bytes();
            status.len() > 3 && status[..3].iter().all(u8::is_ascii_digit) && status[3] == b' '
        })
    }

    fn told(&self) -> String {
        let answered = *self.answered.lock().unwrap_or_else(PoisonError::into_inner);
        let deadline = Instant::now() + Self::BEHIND;
        loop {
            let record = self.record.lock().unwrap_or_else(PoisonError::into_inner);
            let noted = record.iter().filter(|line| Self::noted(line)).count();
            if noted >= answered {
                return record.join("\n");
            }
            if Instant::now() > deadline {
                return format!(
                    "{}\n(the test read {answered} answers and the log of the server holds {noted} of their lines)",
                    record.join("\n")
                );
            }
            drop(record);
            thread::sleep(Duration::from_millis(5));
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

    fn logged_by(&self, expected: &str, deadline: Instant) -> Option<String> {
        let log = self.log.lock().expect("log");
        loop {
            let left = deadline.checked_duration_since(Instant::now())?;
            match log.recv_timeout(left) {
                Ok(line) if line.contains(expected) => return Some(line),
                Ok(_) => {}
                Err(_) => return None,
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

    fn stop(&mut self) {
        self.child.kill().expect("the server can be stopped");
        self.child.wait().expect("the server ends");
    }

    fn resumed(&self) -> Live {
        let site = self.directory.join("site");
        let port = self.address.rsplit(':').next().expect("port").to_owned();
        let mut command = Self::server();
        command.current_dir(&site).args(["--port", port.as_str()]);
        Self::launch(command, self.directory.clone(), site.join("index.rs"))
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
        let reply = Self::exchange(&self.address, raw);
        if reply.status != 0 {
            *self.answered.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        }
        reply
    }

    fn exchange(address: &str, raw: &[u8]) -> Reply {
        let mut stream = TcpStream::connect(address).expect("connection to rusterpret");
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
        if thread::panicking() {
            eprintln!(
                "the log of the server at {}:\n{}\nits standard error:\n{}",
                self.address,
                self.told(),
                self.errors.shown()
            );
        }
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
    let entry = "`pub fn run` with parameters of integer types up to 64 bits, `bool`, `&str` or `Option<&str>`, returning an integer, `String`, `&'static str` or a struct with the fields `status: u16`, `location: Option<String>` and `body: String`";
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
            "pub fn run(x: i32) -> String {\n    match std::os::unix::fs::chown(\".\", None, None) {\n        Ok(()) => format!(\"{x}\"),\n        Err(error) => format!(\"{x} {error}\"),\n    }\n}\n",
            "chown`",
        ),
        (
            "pub fn run(x: i32) -> String {\n    match std::env::var(\"HOME\") {\n        Ok(text) => text,\n        Err(error) => format!(\"{x} {error}\"),\n    }\n}\n",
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
    for (source, named) in [
        (
            "pub fn run(x: usize) -> usize {\n    std::env::args().count() + x\n}\n",
            "the program reached the arguments of the process, which is not supported yet",
        ),
        (
            "pub fn run(x: usize) -> usize {\n    std::env::vars().count() + x\n}\n",
            "the program reached the environment of the process, which is not supported yet",
        ),
        (
            "pub fn run(x: usize) -> usize {\n    std::thread::spawn(move || x + 1).join().unwrap_or(0)\n}\n",
            "the program reached the start of a thread, which is not supported yet",
        ),
        (
            "pub fn run(x: usize) -> usize {\n    std::thread::scope(|scope| scope.spawn(|| x + 1).join().unwrap_or(0))\n}\n",
            "the program reached the start of a thread, which is not supported yet",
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
        assert!(reached.body.ends_with(named), "{}", reached.body);
    }
    live.write(
        "use std::backtrace::{Backtrace, BacktraceStatus};\n\npub fn run(x: i32) -> i32 {\n    match Backtrace::capture().status() {\n        BacktraceStatus::Disabled => x,\n        _ => -x,\n    }\n}\n",
    );
    assert_eq!(live.run(7).body, "7");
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
        assert_eq!(numbers.len(), 3, "{line}");
        (reply.body, numbers[0], numbers[1], numbers[2])
    };
    let variant = format!("{}\n", Live::DOUBLED);
    let (first, seed, added, sent) = prepared(Live::DOUBLED, 7);
    assert_eq!(first, "14");
    assert!(
        seed > 0,
        "an analysis process must start with the library functions of a panic"
    );
    let kept = seed + added;
    assert_eq!(
        sent, kept,
        "the first preparation of a page sends every kept library function"
    );
    let (second, again, more, sent) = prepared(&variant, 7);
    assert_eq!((second.as_str(), again, more, sent), ("14", kept, 0, 0));
    let (text, before, grown, sent) = prepared(Live::COLLECTIONS, 39);
    assert_eq!(text, collections::run(39));
    assert_eq!(before, kept);
    assert!(
        grown > 0,
        "a page that uses more of the library must add to the kept functions"
    );
    assert_eq!(sent, grown, "only the added library functions are sent");
    let (back, all, none, sent) = prepared(Live::DOUBLED, 7);
    assert_eq!((back.as_str(), all, none, sent), ("14", kept + grown, 0, 0));
    let (text, all, none, sent) = prepared(Live::COLLECTIONS, 39);
    assert_eq!(
        (text, all, none, sent),
        (collections::run(39), kept + grown, 0, 0)
    );
    live.write(Live::SYSTEM);
    live.agrees_on_text(system::run, 39);
    live.write(Live::ABSTRACTIONS);
    live.agrees_on_text(abstractions::run, 39);
    live.write(Live::SYSTEM);
    live.agrees_on_text(system::run, -7);
}

#[test]
fn kept_library_functions_are_sent_once_per_page_and_analysis_process() {
    const PAGES: usize = 17;
    let gate = Gate::open();
    let page = |n: usize| format!("pub fn run() -> i32 {{\n    {n}\n}}\n");
    let named: Vec<(String, String)> = (0..PAGES)
        .map(|n| (format!("p{n:02}.rs"), page(n)))
        .collect();
    let files: Vec<(&str, &str)> = named
        .iter()
        .map(|(name, source)| (name.as_str(), source.as_str()))
        .collect();
    let live = Live::gated("sent", &files, &gate);
    let prepared = |n: usize, query: &str| {
        let reply = live.through(&gate, &format!("/p{n:02}{query}"), &format!("p{n:02}.rs"));
        let line = live.logged("library functions kept");
        let numbers: Vec<u32> = line
            .rsplit('(')
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|word| word.parse().ok())
            .collect();
        assert_eq!(numbers.len(), 3, "{line}");
        assert_eq!(reply.status, 200, "{}", reply.body);
        (reply.body, numbers[0] + numbers[1], numbers[2])
    };
    let (body, stocked, sent) = prepared(0, "");
    assert_eq!((body.as_str(), sent), ("0", stocked));
    fs::write(live.site("p00.rs"), page(100)).expect("edit");
    let (body, again, sent) = prepared(0, "");
    assert_eq!((body.as_str(), again, sent), ("100", stocked, 0));
    for n in 1..PAGES {
        let (body, all, sent) = prepared(n, "");
        assert_eq!(
            (body, sent),
            (n.to_string(), all),
            "a page new to the analysis process gets every kept function"
        );
    }
    fs::write(live.site("p00.rs"), page(200)).expect("edit");
    let (body, all, sent) = prepared(0, "");
    assert_eq!(
        (body.as_str(), sent),
        ("200", all),
        "the analysis process forgot the oldest page, so everything is sent again"
    );
    let last = PAGES - 1;
    let file = format!("p{last:02}.rs");
    fs::write(live.site(&file), Live::ALLOCATOR).expect("edit");
    let (_, own, sent) = prepared(last, "?x=0");
    assert_eq!(
        sent, own,
        "a page with its own allocator sends its own functions"
    );
    fs::write(live.site(&file), page(300)).expect("edit");
    let (body, _, sent) = prepared(last, "");
    assert_eq!(
        (body.as_str(), sent),
        ("300", 0),
        "a page with its own allocator leaves the kept functions of the page as they were"
    );
}

#[test]
fn a_page_returns_to_the_analysis_process_that_keeps_its_functions() {
    let gate = Gate::open();
    let page = |n: usize| format!("pub fn run() -> i32 {{\n    {n}\n}}\n");
    let live = Live::gated("keeper", &[("a.rs", &page(1)), ("b.rs", &page(2))], &gate);
    let sent = |name: &str, version: usize| {
        let line = live.logged(&format!("prepared {name}.rs version {version} "));
        let numbers: Vec<u32> = line
            .rsplit('(')
            .next()
            .unwrap_or("")
            .split(' ')
            .filter_map(|word| word.parse().ok())
            .collect();
        assert_eq!(numbers.len(), 3, "{line}");
        (numbers[0] + numbers[1], numbers[2])
    };
    let (first, second) = thread::scope(|scope| {
        let first = scope.spawn(|| live.get("/a"));
        let held = gate.next("a.rs");
        let second = live.through(&gate, "/b", "b.rs");
        held.release();
        (first.join().expect("request"), second)
    });
    assert_eq!((first.body.as_str(), second.body.as_str()), ("1", "2"));
    assert_eq!(
        live.analysers().len(),
        2,
        "the second page was prepared while the first analysis process was busy"
    );
    let (kept, all) = sent("b", 1);
    assert_eq!(all, kept);
    let (kept, all) = sent("a", 1);
    assert_eq!(all, kept);
    for (round, name) in ["b", "a", "a", "b", "b", "a"].into_iter().enumerate() {
        fs::write(live.site(&format!("{name}.rs")), page(10 + round)).expect("edit");
        let reply = live.through(&gate, &format!("/{name}"), &format!("{name}.rs"));
        assert_eq!(reply.body, (10 + round).to_string());
        let version = reply
            .header("x-rusterpret-version")
            .parse()
            .expect("version");
        assert_eq!(
            sent(name, version).1,
            0,
            "{name}.rs in round {round} went to an analysis process that does not keep its functions"
        );
    }
}

#[test]
fn seed_of_an_analysis_process_is_kept_in_the_cache_folder() {
    drop(Live::start("seed-shared", Live::DOUBLED));
    let version = concat!(env!("CARGO_PKG_VERSION"), "-");
    let named = |path: &PathBuf, start: &str| {
        path.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(start))
    };
    let other = std::env::var("RUSTERPRET_TARGET")
        .ok()
        .map(|target| format!("-for-{target}"));
    let suited = |path: &PathBuf| {
        let name = path.to_string_lossy();
        match &other {
            Some(other) if name.ends_with(other.as_str()) => true,
            _ => !name.contains("-for-"),
        }
    };
    let found: Vec<PathBuf> = fs::read_dir(Live::CACHE)
        .expect("cache folder")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| named(path, version) && suited(path))
        .collect();
    let shared = found
        .iter()
        .find(|path| other.is_some() && path.to_string_lossy().contains("-for-"))
        .or(found.first())
        .cloned()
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

#[test]
fn catalogue_of_calls_answers_like_native_rust() {
    let live = Live::start("calls", Live::CALLS);
    let cases = calls::cases();
    assert_eq!(cases.len(), 22_400);
    let step = if Random::rounds() >= 20_000 { 1 } else { 29 };
    let first = Random::seeded().below(step) as usize;
    for x in cases.into_iter().skip(first).step_by(step as usize) {
        let reply = live.run(x);
        let expected = Live::native(|| calls::run(x));
        Live::matches(&reply, expected, &format!("case {x:#x}"));
    }
}

#[test]
fn more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order() {
    let live = Live::start("forms", Live::FORMS);
    for x in forms::cases() {
        let reply = live.run(x);
        let expected = Live::native(|| forms::run(x));
        Live::matches(&reply, expected, &format!("case {x}"));
    }
}

#[test]
fn a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program() {
    use std::os::unix::process::ExitStatusExt;
    let live = Live::interface(
        "boundary",
        &[("index.rs", Live::DOUBLED), ("boundary.rs", Live::BOUNDARY)],
    );
    let work = live.directory.join("native");
    let main = "\nfn main() {\n    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    println!(\"{}\", run(x));\n}\n";
    let binary = Process::built("boundary.rs", Live::BOUNDARY, main, &work);
    let ran = |x: i32| {
        Command::new(&binary)
            .arg(x.to_string())
            .current_dir(&work)
            .output()
            .expect("the native program must run")
    };
    let asked = |x: i32| {
        let reply = live.api(
            "run",
            &format!("{{\"page\":\"/boundary\",\"arguments\":{{\"x\":{x}}}}}"),
        );
        Parsed::parse(&reply.body)
    };
    let returned = ran(0);
    assert_eq!(String::from_utf8_lossy(&returned.stdout), "ok=17\n");
    let answer = asked(0);
    assert_eq!(answer.get("status"), &Parsed::Number(String::from("200")));
    assert_eq!(answer.get("body").text(), "ok=17");
    let aborted = ran(2);
    assert_eq!(aborted.status.signal(), Some(6), "native Rust aborts");
    assert!(aborted.stdout.is_empty());
    let native = String::from_utf8_lossy(&aborted.stderr);
    assert!(native.contains("leaving C"), "{native}");
    assert!(
        native.contains("panic in a function that cannot unwind"),
        "{native}"
    );
    let answer = asked(2);
    assert_eq!(answer.get("status"), &Parsed::Number(String::from("500")));
    assert_eq!(
        answer.get("headers").get("X-Rusterpret-Error").text(),
        "runtime"
    );
    let body = answer.get("body").text();
    assert!(body.contains("the program aborted"), "{body}");
    assert!(answer.get("printed").text().contains("leaving C"));
    let after = asked(0);
    assert_eq!(after.get("body").text(), "ok=17", "the server serves on");
}

#[test]
fn a_saved_waker_resumes_a_pending_future_like_native_rust() {
    #[path = "programs/waking.rs"]
    mod waking;

    let live = Live::start("waking", include_str!("programs/waking.rs"));
    let expected = waking::run();
    assert_eq!(expected, "first=Pending before=0 after=1 second=Ready(42)");
    Live::matches(&live.get("/"), Ok(expected), "wake after Pending");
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

struct Process;

impl Process {
    const MAIN: &'static str = "\nfn main() -> std::process::ExitCode {\n    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    std::process::ExitCode::from(run(x) as u8)\n}\n";
    const PANICKED: i32 = 101;
    const NOTE: &'static str =
        "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";

    fn built(name: &str, source: &str, main: &str, work: &std::path::Path) -> PathBuf {
        Live::put(&work.join(name), format!("{source}{main}").as_bytes());
        let binary = work.join(name.trim_end_matches(".rs"));
        let mut compiler = Command::new("rustc");
        for (variable, _) in std::env::vars_os() {
            let named = variable.to_string_lossy();
            if named.starts_with("CARGO_") && named != "CARGO_HOME" {
                compiler.env_remove(&variable);
            }
        }
        let built = compiler
            .args(Suite::FLAGS)
            .arg(name)
            .arg("-o")
            .arg(&binary)
            .current_dir(work)
            .output()
            .expect("rustc must run");
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        binary
    }

    fn ran(binary: &std::path::Path, work: &std::path::Path, x: i32) -> (Option<i32>, String) {
        let merged = work.join("output");
        let file = fs::File::create(&merged).expect("file for the output");
        let status = Command::new(binary)
            .arg(x.to_string())
            .stdout(file.try_clone().expect("a second handle of the file"))
            .stderr(file)
            .status()
            .expect("the native program must run");
        (
            status.code(),
            fs::read_to_string(&merged).expect("output of the native program"),
        )
    }

    fn agrees(name: &str, source: &str, cases: std::ops::RangeInclusive<i32>) -> Vec<i32> {
        let file = format!("{name}.rs");
        let live = Live::interface(name, &[("index.rs", Live::DOUBLED), (&file, source)]);
        let work = live.directory.join("native");
        let binary = Self::built(&file, source, Self::MAIN, &work);
        let mut silent = Vec::new();
        for x in cases {
            let (code, native) = Self::ran(&binary, &work, x);
            let reply = live.api(
                "run",
                &format!("{{\"page\":\"/{name}\",\"arguments\":{{\"x\":{x}}}}}"),
            );
            let answer = Parsed::parse(&reply.body);
            let status = answer.get("status");
            match code {
                Some(Self::PANICKED) => {
                    assert_eq!(status, &Parsed::Number(String::from("500")), "x={x}");
                    assert_eq!(
                        answer.get("headers").get("X-Rusterpret-Error").text(),
                        "runtime",
                        "x={x}"
                    );
                }
                Some(code) => {
                    assert_eq!(
                        status,
                        &Parsed::Number(String::from("200")),
                        "x={x}: {}",
                        reply.body
                    );
                    assert_eq!(answer.get("body").text(), code.to_string(), "x={x}");
                }
                None => panic!("x={x}: the native program was stopped by a signal"),
            }
            assert_eq!(
                Self::told(answer.get("printed").text()),
                Self::heard(&native),
                "x={x}"
            );
            if native.is_empty() {
                silent.push(x);
            }
        }
        silent
    }

    fn told(text: &str) -> String {
        let mut parts = text.split("thread 'main' (");
        let mut steady = parts.next().unwrap_or("").to_owned();
        for part in parts {
            let rest = part.trim_start_matches(|digit: char| digit.is_ascii_digit());
            match rest.strip_prefix(") panicked at ") {
                Some(report) => steady.push_str(&format!("thread 'main' panicked at {report}")),
                None => steady.push_str(&format!("thread 'main' ({part}")),
            }
        }
        steady
    }

    fn heard(native: &str) -> String {
        let told = Self::told(native);
        let report = told.find(" panicked at ").unwrap_or(told.len());
        match told[report..].find(Self::NOTE) {
            Some(at) => format!(
                "{}{}",
                &told[..report + at],
                &told[report + at + Self::NOTE.len()..]
            ),
            None => told,
        }
    }
}

struct Review;

impl Review {
    const FOLDER: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/review");
    const PARTS: [&'static str; 3] = ["pages", "found", "found2"];
    const INPUTS: [i32; 19] = [
        -7, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 39,
    ];
    const MAIN: &'static str = "\nfn main() {\n    let x: i32 = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    let answer = run(x).to_string();\n    let _ = std::fs::write(std::env::args().nth(2).unwrap_or_default(), answer);\n}\n";
    const PATIENCE: Duration = Duration::from_secs(60);
    const SPARSE: usize = 17;
    const WIDER_GROUPS: [(&'static str, &'static [i32]); 4] = [
        ("pages/l17-allocator-accounting.rs", &Review::INPUTS),
        ("pages/m25-hash-order.rs", &[11]),
        ("found2/02-hash-table-layout.rs", &Review::INPUTS),
        ("found2/09-hash-capacity.rs", &[-7, 1, 2, 3, 4, 5, 6, 7]),
    ];
    const DETECTED: [(&'static str, &'static [i32]); 1] = [("pages/d08-library-for-miri.rs", &[0])];
    const DIFFERENT: [(&'static str, usize); 27] = [
        ("pages/d02-environment.rs", 4),
        ("pages/d04-async-closure.rs", 19),
        ("pages/d05-runtime-services.rs", 8),
        ("pages/d06-environment-more.rs", 11),
        ("pages/d07-process-identity.rs", 2),
        ("pages/d08-library-for-miri.rs", 2),
        ("pages/e02-output-more.rs", 2),
        ("pages/l05-char-tables.rs", 3),
        ("pages/l08-maps-and-sets.rs", 3),
        ("pages/l19-allocator-runtime.rs", 19),
        ("pages/m08-names.rs", 9),
        ("pages/m26-panic-allocations.rs", 19),
        ("pages/m27-panic-loop.rs", 11),
        ("pages/r-big-string.rs", 19),
        ("pages/r-run-tracked.rs", 1),
        ("pages/w13-game-boards.rs", 1),
        ("pages/w24-bytecode-machine.rs", 3),
        ("pages/w34-large-text.rs", 5),
        ("found/04-std-source-path-in-panic.rs", 19),
        ("found/05-crate-name-in-type-names.rs", 19),
        ("found/10-printed-cut-at-one-mebibyte.rs", 19),
        ("found2/01-std-source-path-two-forms.rs", 16),
        ("found2/04-caught-panics-exhaust-the-heap.rs", 2),
        ("found2/05-arguments-and-variables-are-empty.rs", 19),
        ("found2/06-backtrace-status.rs", 1),
        ("found2/07-type-id-text.rs", 1),
        ("found2/08-panic-allocation-count.rs", 19),
    ];

    fn files() -> Vec<(String, PathBuf)> {
        let mut files = Vec::new();
        for part in Self::PARTS {
            let folder = PathBuf::from(Self::FOLDER).join(part);
            let mut found: Vec<PathBuf> = fs::read_dir(&folder)
                .expect("the pages of the review")
                .map(|entry| entry.expect("entry").path())
                .collect();
            found.sort();
            for path in found {
                let name = path.file_name().expect("name").to_string_lossy();
                files.push((format!("{part}/{name}"), path));
            }
        }
        files
    }

    fn expected(listed: &str) -> (usize, Vec<i32>) {
        let inputs = |list: &[(&str, &[i32])], applies: bool| {
            list.iter()
                .filter(|(known, _)| applies && *known == listed)
                .flat_map(|(_, inputs)| inputs.iter().copied())
                .collect::<Vec<i32>>()
        };
        let native = cfg!(target_arch = "x86_64");
        let page = std::env::var("RUSTERPRET_TARGET")
            .ok()
            .filter(|target| !target.is_empty())
            .map_or(native, |target| target.starts_with("x86_64"));
        let count = Self::DIFFERENT
            .iter()
            .find(|(known, _)| *known == listed)
            .map_or(0, |(_, count)| *count);
        let mut platform = inputs(&Self::WIDER_GROUPS, native);
        platform.extend(inputs(&Self::DETECTED, native && page && Self::sse3()));
        (count, platform)
    }

    #[cfg(target_arch = "x86_64")]
    fn sse3() -> bool {
        std::arch::is_x86_feature_detected!("sse3")
    }

    #[cfg(not(target_arch = "x86_64"))]
    fn sse3() -> bool {
        false
    }

    fn decoded(text: &str) -> Vec<u8> {
        let digit = |letter: u8| match letter {
            b'A'..=b'Z' => u32::from(letter - b'A'),
            b'a'..=b'z' => u32::from(letter - b'a') + 26,
            b'0'..=b'9' => u32::from(letter - b'0') + 52,
            b'+' => 62,
            _ => 63,
        };
        let mut bytes = Vec::new();
        for group in text.trim_end_matches('=').as_bytes().chunks(4) {
            let bits = group
                .iter()
                .fold(0u32, |bits, letter| bits << 6 | digit(*letter))
                << (6 * (4 - group.len()));
            bytes.extend_from_slice(&bits.to_be_bytes()[1..group.len()]);
        }
        bytes
    }

    fn native(
        binary: &std::path::Path,
        work: &std::path::Path,
        x: i32,
    ) -> (Option<i32>, String, String) {
        let (merged, answer) = (work.join("output"), work.join("answer"));
        let _ = fs::remove_file(&answer);
        let file = fs::File::create(&merged).expect("file for the output");
        let mut child = Command::new(binary)
            .arg(x.to_string())
            .arg(&answer)
            .current_dir(work)
            .stdin(Stdio::null())
            .stdout(file.try_clone().expect("a second handle of the file"))
            .stderr(file)
            .spawn()
            .expect("the native program must run");
        let started = Instant::now();
        let code = loop {
            match child.try_wait().expect("the state of the native program") {
                Some(status) => break status.code(),
                None if started.elapsed() > Self::PATIENCE => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                None => thread::sleep(Duration::from_millis(1)),
            }
        };
        let read = |path: &std::path::Path| {
            String::from_utf8_lossy(&fs::read(path).unwrap_or_default()).into_owned()
        };
        (code, read(&merged), read(&answer))
    }

    fn agrees(
        live: &Live,
        binary: &std::path::Path,
        work: &std::path::Path,
        page: &str,
        x: i32,
    ) -> (bool, bool) {
        let (code, printed, body) = Self::native(binary, work, x);
        let reply = live.api(
            "run",
            &format!("{{\"page\":\"/{page}\",\"arguments\":{{\"x\":{x}}}}}"),
        );
        let answer = Parsed::parse(&reply.body);
        if answer.find("status").is_none() {
            return (false, false);
        }
        let status = answer.get("status");
        let shown = Process::told(answer.get("printed").text()) == Process::heard(&printed);
        let answered = status == &Parsed::Number(String::from("200"));
        match code {
            Some(0) => {
                let text = answer.get("body").text();
                let returned = match answer.get("encoding").text() {
                    "base64" => String::from_utf8_lossy(&Self::decoded(text)).into_owned(),
                    _ => text.to_owned(),
                };
                (answered && returned == body && shown, answered && shown)
            }
            Some(Process::PANICKED) => {
                let kind = answer.get("headers").find("X-Rusterpret-Error");
                let runtime = status == &Parsed::Number(String::from("500"))
                    && kind == Some(&Parsed::Text(String::from("runtime")));
                (runtime && shown, false)
            }
            _ => (false, false),
        }
    }
}

#[test]
fn pages_of_the_review_answer_like_native_rust_where_they_did() {
    let step = if Random::rounds() >= 20_000 {
        1
    } else {
        Review::SPARSE
    };
    let chosen: Vec<(String, PathBuf)> = Review::files()
        .into_iter()
        .filter(|(_, path)| path.extension().is_some_and(|kind| kind == "rs"))
        .step_by(step)
        .collect();
    let data: Vec<(String, String)> = Review::files()
        .into_iter()
        .filter(|(_, path)| path.extension().is_none_or(|kind| kind != "rs"))
        .map(|(_, path)| {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            (
                name,
                fs::read_to_string(&path).expect("a data file of the review"),
            )
        })
        .collect();
    let sources: Vec<(String, String)> = chosen
        .iter()
        .map(|(_, path)| {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            (
                name,
                fs::read_to_string(path).expect("a page of the review"),
            )
        })
        .collect();
    let mut site: Vec<(&str, &str)> = vec![("index.rs", Live::DOUBLED)];
    site.extend(
        sources
            .iter()
            .chain(&data)
            .map(|(name, text)| (name.as_str(), text.as_str())),
    );
    let live = Live::interface("review", &site);
    let work = live.directory.join("native");
    for (name, text) in &data {
        Live::put(&work.join(name), text.as_bytes());
    }
    let mut wrong = Vec::new();
    for ((listed, _), (name, source)) in chosen.iter().zip(&sources) {
        let binary = Process::built(name, source, Review::MAIN, &work);
        let page = name.trim_end_matches(".rs");
        let compared: Vec<(i32, bool, bool)> = Review::INPUTS
            .into_iter()
            .map(|x| {
                let (same, answered) = Review::agrees(&live, &binary, &work, page, x);
                (x, same, answered)
            })
            .collect();
        let different: Vec<i32> = compared
            .iter()
            .filter(|(_, same, _)| !same)
            .map(|(x, ..)| *x)
            .collect();
        let (count, platform) = Review::expected(listed);
        let unanswered: Vec<i32> = compared
            .iter()
            .filter(|(x, _, answered)| platform.contains(x) && !answered)
            .map(|(x, ..)| *x)
            .collect();
        let missing: Vec<i32> = platform
            .iter()
            .filter(|x| !different.contains(x))
            .copied()
            .collect();
        if different.len() != count + platform.len()
            || !missing.is_empty()
            || !unanswered.is_empty()
        {
            wrong.push(format!(
                "{listed}: {} inputs differ ({different:?}), expected {count} on every system and {platform:?} on this one; agreeing where they should differ: {missing:?}; not answered with 200 and the same output: {unanswered:?}",
                different.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let known = Review::files();
    let listed = Review::DIFFERENT
        .iter()
        .map(|(name, _)| name)
        .chain(Review::WIDER_GROUPS.iter().map(|(name, _)| name))
        .chain(Review::DETECTED.iter().map(|(name, _)| name));
    for listed in listed {
        assert!(
            known.iter().any(|(name, _)| name == listed),
            "{listed} is expected to differ and is not there"
        );
    }
}

#[test]
fn a_page_prints_what_the_native_program_prints_until_its_end() {
    let silent = Process::agrees("printing", Live::PRINTING, 0..=25);
    assert_eq!(silent, [0], "only the first case prints nothing");
}

#[test]
fn a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system() {
    let silent = Process::agrees("process", Live::PROCESS, 0..=6);
    assert_eq!(silent, [0], "only the first case prints nothing");
}

#[test]
fn a_page_that_ends_the_process_prints_what_the_native_program_prints() {
    let live = Live::interface(
        "exit",
        &[("index.rs", Live::DOUBLED), ("exit.rs", Live::EXIT)],
    );
    let work = live.directory.join("native");
    let binary = Process::built("exit.rs", Live::EXIT, Process::MAIN, &work);
    for x in [-1, 0, 1, 2, 3] {
        let (code, native) = Process::ran(&binary, &work, x);
        let code = code.expect("the native program must end by itself");
        let reply = live.api(
            "run",
            &format!("{{\"page\":\"/exit\",\"arguments\":{{\"x\":{x}}}}}"),
        );
        let answer = Parsed::parse(&reply.body);
        let body = answer.get("body").text();
        if x < 0 {
            assert_eq!(
                answer.get("status"),
                &Parsed::Number(String::from("200")),
                "{}",
                reply.body
            );
            let returned: i32 = body.parse().expect("an integer");
            assert_eq!(i32::from(returned as u8), code, "x={x}");
        } else {
            assert_eq!(
                answer.get("status"),
                &Parsed::Number(String::from("500")),
                "{}",
                reply.body
            );
            assert_eq!(
                answer.get("headers").get("X-Rusterpret-Error").text(),
                "runtime"
            );
            let ended = format!("the program ended the process with exit code {code}");
            assert!(body.ends_with(&ended), "x={x}: {body}");
        }
        assert_eq!(
            Process::told(answer.get("printed").text()),
            Process::heard(&native),
            "x={x}"
        );
    }
}

#[test]
fn caller_locations_and_constructors_as_functions_answer_like_native_rust() {
    let live = Live::start("callers", Live::CALLERS);
    live.agrees_on_text_samples(callers::run);
}

#[test]
fn searches_in_text_and_vectors_of_the_processor_answer_like_native_rust() {
    let live = Live::start("text", Live::TEXT);
    live.agrees_on_text_samples(text::run);
}

#[test]
fn reductions_over_vector_lanes_answer_like_native_rust() {
    let live = Live::start("lanes", Live::LANES);
    live.agrees_on_text_samples(lanes::run);
}

#[test]
fn instant_follows_a_clock_of_its_own_like_native_rust() {
    let live = Live::start("instant", Live::INSTANT);
    for x in [0, 1, 7, 199, -1] {
        live.agrees_on_text(instant::run, x);
    }
}

#[test]
fn a_global_allocator_of_the_page_is_called_like_in_the_native_program() {
    let silent = Process::agrees("allocator", Live::ALLOCATOR, 0..=7);
    assert_eq!(silent, [0], "only the first case prints nothing");
}

#[test]
fn a_panic_inside_the_library_names_the_place_the_native_program_names() {
    let silent = Process::agrees("places", Live::PLACES, -1..=22);
    assert_eq!(silent, [0, 22], "the first and the last case do not panic");
}

#[test]
fn memory_nobody_wrote_is_marked_in_the_tests_and_zero_otherwise() {
    let source = "use std::alloc::{self, Layout};\n\npub fn run() -> u64 {\n    let layout = Layout::new::<u64>();\n    unsafe {\n        let fresh = alloc::alloc(layout).cast::<u64>();\n        let found = fresh.read();\n        alloc::dealloc(fresh.cast(), layout);\n        found\n    }\n}\n";
    let marked = Live::start("marked", source);
    assert_eq!(
        marked.get("/").body,
        u64::from_le_bytes([0xA5; 8]).to_string()
    );
    let plain = Live::plain("unmarked", source);
    assert_eq!(plain.get("/").body, "0");
}

#[test]
fn the_process_number_is_the_server_and_no_output_is_a_terminal() {
    let live = Live::start(
        "process-number",
        "pub fn run() -> u32 {\n    std::process::id()\n}\n",
    );
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body),
        (200, live.child.id().to_string())
    );
    live.write("use std::io::IsTerminal;\n\npub fn run() -> String {\n    let (input, output, errors) = (std::io::stdin(), std::io::stdout(), std::io::stderr());\n    format!(\"{} {} {}\", input.is_terminal(), output.is_terminal(), errors.is_terminal())\n}\n");
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "false false false")
    );
}

#[test]
fn a_value_aligned_beyond_a_page_on_the_stack_is_reported() {
    let live = Live::start(
        "aligned",
        "#[repr(align(8192))]\nstruct Wide(u8);\n\npub fn run(x: u8) -> usize {\n    let wide = Wide(x);\n    std::ptr::from_ref(&wide) as usize % 8192 + usize::from(wide.0)\n}\n",
    );
    let reply = live.get("/?x=3");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(
        reply
            .body
            .contains("a value on the stack that is aligned to more than 4096 bytes"),
        "{}",
        reply.body
    );
}

#[test]
fn closures_as_function_pointers_and_thread_locals_answer_like_native_rust() {
    let live = Live::start("pointers", Live::POINTERS);
    live.agrees_on_text_samples(pointers::run);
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
fn a_form_is_posted_redirected_and_confirmed_like_native_rust() {
    let live = Live::interface(
        "vorgang",
        &[
            ("index.rs", Live::DOUBLED),
            ("vorgang.rs", Live::VORGANG),
            ("about.html", "<p>about</p>\n"),
        ],
    );
    let native = |answer: vorgang::Antwort| (answer.status, answer.location, answer.body);
    let shown = live.get("/vorgang");
    Live::answers(&shown, native(vorgang::run(None)), "GET /vorgang");
    assert!(
        shown
            .body
            .contains("<form method=\"post\" action=\"/vorgang\">")
    );
    let posted = live.submit("/vorgang", "id=A-101");
    Live::answers(&posted, native(vorgang::post("A-101")), "POST id=A-101");
    assert_eq!(posted.status, 303);
    let location = posted.header("location").to_owned();
    assert!(location.starts_with("/vorgang?"), "{location}");
    let confirmed = live.get(&location);
    let erledigt = location.rsplit('=').next().expect("value");
    Live::answers(
        &confirmed,
        native(vorgang::run(Some(erledigt))),
        "GET after the redirect",
    );
    assert!(confirmed.body.contains("Formular verarbeitet"));
    assert!(confirmed.body.contains("Diese Seite speichert nichts"));
    let reloaded = live.get(&location);
    Live::answers(&reloaded, native(vorgang::run(Some(erledigt))), "reload");
    let line = format!("GET {location} -> 200 OK");
    live.logged(&line);
    live.logged(&line);
    Live::answers(
        &live.submit("/vorgang", "id=A%2D101"),
        native(vorgang::post("A-101")),
        "percent-encoded id",
    );
    for id in ["B-7", "A-1010", "", "A 101"] {
        let body = format!("id={}", id.replace(' ', "+"));
        Live::answers(
            &live.submit("/vorgang", &body),
            native(vorgang::post(id)),
            id,
        );
    }
    Live::answers(
        &live.get("/vorgang?erledigt=B-7"),
        native(vorgang::run(Some("B-7"))),
        "unknown in the address",
    );
    let missing = live.submit("/vorgang", "");
    assert_eq!(
        (missing.status, missing.body.as_str()),
        (400, "Form field id is missing: `post` takes `id: &str`.")
    );
    let twice = live.submit("/vorgang", "id=A-101&id=A-102");
    assert_eq!(
        (twice.status, twice.body.as_str()),
        (400, "Form field id was given more than once.")
    );
    let described = live.api("describe", "{\"page\":\"/vorgang\"}");
    let parsed = Parsed::parse(&described.body);
    assert_eq!(
        parsed.get("returns").text(),
        "response",
        "{}",
        described.body
    );
    let form = parsed.get("form");
    assert_eq!(form.get("returns").text(), "response", "{}", described.body);
    assert_eq!(
        form.get("parameters").items()[0].get("name").text(),
        "id",
        "{}",
        described.body
    );
    let through = live.api(
        "run",
        "{\"page\":\"/vorgang\",\"arguments\":{\"erledigt\":\"A-101\"}}",
    );
    let through = Parsed::parse(&through.body);
    assert_eq!(through.get("status"), &Parsed::Number(String::from("200")));
    assert_eq!(through.get("body").text(), vorgang::run(Some("A-101")).body);
    for (id, status) in [("A-101", "303"), ("B-7", "400")] {
        let over_http = live.submit("/vorgang", &format!("id={id}"));
        let sent = live.api(
            "run",
            &format!("{{\"page\":\"/vorgang\",\"form\":{{\"id\":\"{id}\"}}}}"),
        );
        let sent = Parsed::parse(&sent.body);
        assert_eq!(
            sent.get("status"),
            &Parsed::Number(String::from(status)),
            "{id}"
        );
        assert_eq!(over_http.status.to_string(), status, "{id}");
        assert_eq!(sent.get("body").text(), over_http.body, "{id}");
        assert_eq!(
            sent.get("headers").names().contains(&"Location"),
            !over_http.header("location").is_empty(),
            "{id}"
        );
        if status == "303" {
            assert_eq!(
                sent.get("headers").get("Location").text(),
                over_http.header("location")
            );
        }
    }
    let huge = format!(
        "{{\"page\":\"/vorgang\",\"form\":{{\"id\":\"{}\"}}}}",
        "x".repeat(65534)
    );
    let refused = Parsed::parse(&live.api("run", &huge).body);
    assert_eq!(refused.get("status"), &Parsed::Number(String::from("413")));
    assert!(refused.get("body").text().contains("65536 bytes"));
    assert_eq!(live.get("/?x=21").body, doubled::run(21).to_string());
    let page = live.site("vorgang.rs");
    let edited = Live::VORGANG.replace("Formular verarbeitet", "Formular angekommen");
    fs::write(&page, edited).expect("edit");
    let changed = live.get(&location);
    assert_eq!(changed.status, 200, "{}", changed.body);
    assert!(
        changed.body.contains("Formular angekommen"),
        "{}",
        changed.body
    );
    assert_eq!(changed.header("x-rusterpret-version"), "2");
    assert_eq!(live.submit("/vorgang", "id=A-101").status, 303);
}

struct Foreign;

impl Foreign {
    const APPLE: [(i32, i32); 13] = [
        (11, 35),
        (35, 11),
        (36, 63),
        (37, 77),
        (38, 78),
        (39, 66),
        (40, 62),
        (75, 84),
        (84, 92),
        (95, 45),
        (110, 60),
        (116, 70),
        (122, 69),
    ];

    fn apple() -> bool {
        std::env::var("RUSTERPRET_TARGET")
            .ok()
            .filter(|target| !target.is_empty())
            .unwrap_or_else(|| String::from(env!("RUSTERPRET_HOST")))
            .contains("-apple-")
    }

    fn expected(native: &str) -> String {
        if !Self::apple() {
            return native.to_owned();
        }
        let mut text = native.to_owned();
        let mut marks = Vec::new();
        for (index, (linux, apple)) in Self::APPLE.iter().enumerate() {
            for (before, after) in [("Some(", ")"), ("(os error ", ")"), ("code: ", ",")] {
                let from = format!("{before}{linux}{after}");
                let mark = format!("\u{1}{index}\u{1}{before}{after}");
                text = text.replace(&from, &mark);
                marks.push((mark, format!("{before}{apple}{after}")));
            }
        }
        for (mark, to) in marks {
            text = text.replace(&mark, &to);
        }
        text
    }
}

#[test]
fn files_answer_like_native_rust() {
    let live = Live::folder(
        "files",
        &[("index.rs", Live::DOUBLED), ("files.rs", Live::FILES)],
    );
    let work = live.directory.join("native");
    let main = "\nfn main() {\n    let x: i32 = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    print!(\"{}\", run(x));\n}\n";
    let binary = Process::built("files.rs", Live::FILES, main, &work);
    let folder = work.join("folder");
    fs::create_dir_all(&folder).expect("folder of the native program");
    for place in [&folder, &live.site("")] {
        fs::create_dir_all(place.join(".f27/l/sub"))
            .expect("the folder of a link of the developer");
        std::os::unix::fs::symlink("../target.txt", place.join(".f27/l/sub/up"))
            .expect("a link of the developer that leads up");
    }
    for round in 0..2 {
        for x in 0..=34 {
            let native = Command::new(&binary)
                .arg(x.to_string())
                .current_dir(&folder)
                .output()
                .expect("the native program must run");
            assert!(native.status.success(), "x={x}");
            let reply = live.get(&format!("/files?x={x}"));
            assert_eq!(reply.status, 200, "x={x}: {}", reply.body);
            assert_eq!(
                reply.body,
                Foreign::expected(&String::from_utf8_lossy(&native.stdout)),
                "round {round}, x={x}"
            );
        }
    }
}

#[test]
fn a_page_reaches_files_only_inside_its_folder() {
    let source = "use std::fs;\n\npub fn run(path: &str, text: Option<&str>) -> String {\n    let result = match text {\n        Some(text) => fs::write(path, text).map(|()| String::new()),\n        None => fs::read_to_string(path),\n    };\n    format!(\"{:?}\", result.map_err(|error| error.kind()))\n}\n";
    let listing = "pub fn run() -> usize {\n    std::fs::read_dir(\".\").map(|entries| entries.count()).unwrap_or(0)\n}\n";
    let ways = "use std::fs;\nuse std::os::unix::fs::PermissionsExt;\n\npub fn run(way: &str, path: &str, other: Option<&str>) -> String {\n    let other = other.unwrap_or(\"\");\n    let told = match way {\n        \"list\" => fs::read_dir(path).map(|entries| entries.count().to_string()),\n        \"real\" => fs::canonicalize(path).map(|real| real.display().to_string()),\n        \"link\" => fs::read_link(path).map(|target| target.display().to_string()),\n        \"kind\" => fs::symlink_metadata(path).map(|data| data.file_type().is_symlink().to_string()),\n        \"make\" => std::os::unix::fs::symlink(other, path).map(|()| String::new()),\n        \"hard\" => fs::hard_link(path, other).map(|()| String::new()),\n        \"mode\" => fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map(|()| String::new()),\n        \"copy\" => fs::copy(path, other).map(|count| count.to_string()),\n        _ => std::env::current_dir().map(|here| here.display().to_string()),\n    };\n    format!(\"{:?}\", told.map_err(|error| error.kind()))\n}\n";
    let live = Live::folder(
        "reach",
        &[
            ("index.rs", Live::DOUBLED),
            ("reach.rs", source),
            ("listing.rs", listing),
            ("ways.rs", ways),
        ],
    );
    let outside = live.directory.join("outside.txt");
    fs::write(&outside, "draußen").expect("file outside the site");
    std::os::unix::fs::symlink(&live.directory, live.site("link")).expect("link out of the site");
    std::os::unix::fs::symlink(live.directory.join("made.txt"), live.site("dangling"))
        .expect("link to a missing file outside the site");
    fs::create_dir_all(live.site(".daten")).expect("data folder");
    fs::create_dir_all(live.site("inner")).expect("inner folder");
    std::os::unix::fs::symlink("target.txt", live.site(".daten/inward"))
        .expect("link to a missing file inside the site");
    let fifo = Command::new("mkfifo")
        .arg(live.site(".daten/pipe"))
        .status()
        .expect("mkfifo");
    assert!(fifo.success());
    let inside = live.site(".daten/absolute.txt");
    let reached = |path: &str, text: Option<&str>| {
        let mut target = format!("/reach?path={}", path.replace('/', "%2F"));
        if let Some(text) = text {
            target.push_str(&format!("&text={text}"));
        }
        live.get(&target)
    };
    let ask = |path: &str, text: Option<&str>| {
        let reply = reached(path, text);
        assert_eq!(reply.status, 200, "{path}: {}", reply.body);
        reply.body
    };
    let absolute = outside.display().to_string();
    for (path, text) in [
        ("../outside.txt", None),
        ("../outside.txt", Some("x")),
        (absolute.as_str(), None),
        (absolute.as_str(), Some("x")),
        ("link/outside.txt", None),
        ("link/outside.txt", Some("x")),
        ("inner/../../outside.txt", Some("x")),
        ("/definitely/not/here", None),
        ("dangling", Some("x")),
    ] {
        let reply = reached(path, text);
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{path} {text:?}: {}",
            reply.body
        );
        assert!(
            reply.body.contains(&format!(
                "the program reached the file {path:?}, which lies outside the served folder"
            )),
            "{}",
            reply.body
        );
    }
    assert_eq!(fs::read_to_string(&outside).expect("outside"), "draußen");
    assert!(!live.directory.join("made.txt").exists());
    assert_eq!(
        ask(".daten/missing/inner.txt", Some("innen")),
        "Err(NotFound)"
    );
    assert_eq!(ask(".daten/inner.txt", Some("innen")), "Ok(\"\")");
    assert_eq!(ask(".daten/inward", Some("durch")), "Ok(\"\")");
    assert_eq!(
        fs::read_to_string(live.site(".daten/target.txt")).expect("written through the link"),
        "durch"
    );
    let piped = reached(".daten/pipe", None);
    assert_eq!(
        (piped.status, piped.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        piped.body
    );
    assert!(
        piped
            .body
            .contains("\".daten/pipe\", which is neither a regular file nor a folder"),
        "{}",
        piped.body
    );
    assert_eq!(ask(".daten/../.daten/inner.txt", None), "Ok(\"innen\")");
    let inside_text = inside.display().to_string();
    assert_eq!(ask(&inside_text, Some("ganz")), "Ok(\"\")");
    assert_eq!(ask(".daten/absolute.txt", None), "Ok(\"ganz\")");
    let listed = live.get("/listing");
    let natively = fs::read_dir(live.site("")).expect("the site").count();
    assert_eq!(
        (listed.status, listed.body),
        (200, natively.to_string()),
        "the page lists the served folder as the test does"
    );
    let way = |way: &str, path: &str, other: &str| {
        let mut target = format!("/ways?way={way}&path={}", path.replace('/', "%2F"));
        if !other.is_empty() {
            target.push_str(&format!("&other={}", other.replace('/', "%2F")));
        }
        live.get(&target)
    };
    fs::create_dir_all(live.site("inner/deeper")).expect("folder inside the site");
    fs::write(live.site("inner/x.txt"), "innen").expect("file inside the site");
    let outside_folder = live.directory.display().to_string();
    let mode = || {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(&outside)
            .expect("outside")
            .permissions()
            .mode()
    };
    let before = mode();
    for (name, path, other, reached) in [
        ("list", "..", "", ".."),
        ("list", "link", "", "link"),
        ("list", outside_folder.as_str(), "", outside_folder.as_str()),
        ("real", "../outside.txt", "", "../outside.txt"),
        ("real", "link/outside.txt", "", "link/outside.txt"),
        ("real", "link", "", "link"),
        ("link", "link", "", "link"),
        ("kind", "link", "", "link"),
        ("kind", "dangling", "", "dangling"),
        ("make", "made-link", "../outside.txt", "../outside.txt"),
        ("make", "made-link", absolute.as_str(), absolute.as_str()),
        (
            "make",
            "inner/made-link",
            "../../outside.txt",
            "inner/../../outside.txt",
        ),
        ("hard", "../outside.txt", "hard.txt", "../outside.txt"),
        ("hard", "inner/x.txt", "../hard.txt", "../hard.txt"),
        ("mode", "../outside.txt", "", "../outside.txt"),
        ("copy", "../outside.txt", "in.txt", "../outside.txt"),
        ("copy", "inner/x.txt", "../copied.txt", "../copied.txt"),
    ] {
        let reply = way(name, path, other);
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name} {path} {other}: {}",
            reply.body
        );
        assert!(
            reply.body.contains(&format!(
                "the program reached the file {reached:?}, which lies outside the served folder"
            )),
            "{name} {path} {other}: {}",
            reply.body
        );
    }
    assert_eq!(mode(), before, "the mode of the file outside is unchanged");
    for name in ["made-link", "inner/made-link", "hard.txt", "in.txt"] {
        assert!(fs::symlink_metadata(live.site(name)).is_err(), "{name}");
    }
    for name in ["hard.txt", "copied.txt"] {
        assert!(!live.directory.join(name).exists(), "{name}");
    }
    let real = fs::canonicalize(live.site("")).expect("the site");
    let real_text = real.display().to_string();
    for (name, path, other, expected) in [
        ("here", "", "", format!("Ok({real_text:?})")),
        (
            "real",
            "inner/./deeper/..",
            "",
            format!("Ok({:?})", real.join("inner").display().to_string()),
        ),
        ("make", "inward", "inner", String::from("Ok(\"\")")),
        ("list", "inward", "", String::from("Ok(\"2\")")),
        ("link", "inward", "", String::from("Ok(\"inner\")")),
        ("kind", "inward", "", String::from("Ok(\"true\")")),
        ("kind", ".daten/inward", "", String::from("Ok(\"true\")")),
        (
            "hard",
            "inner/x.txt",
            "inner/y.txt",
            String::from("Ok(\"\")"),
        ),
        (
            "copy",
            "inner/x.txt",
            "inner/z.txt",
            String::from("Ok(\"5\")"),
        ),
        ("mode", "inner/z.txt", "", String::from("Ok(\"\")")),
    ] {
        let reply = way(name, path, other);
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, expected.as_str()),
            "{name} {path} {other}"
        );
    }
    assert_eq!(
        fs::read_to_string(live.site("inner/y.txt")).expect("hard link"),
        "innen"
    );
}

#[test]
fn cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write() {
    use std::os::unix::fs::PermissionsExt;
    let mut first = Live::folder(
        "ablage",
        &[
            ("index.rs", Live::DOUBLED),
            ("vorgaenge.rs", Live::ABLAGE),
            ("speicher.rs", Live::SPEICHER),
        ],
    );
    let native = first.directory.join("native").join(".daten");
    let data = first.site(".daten");
    let stored = data.join("erledigt.txt");
    let natively = |answer: ablage::Antwort| (answer.status, answer.location, answer.body);
    Live::answers(
        &first.get("/vorgaenge"),
        natively(ablage::liste(&native, None)),
        "nothing stored yet",
    );
    fs::create_dir_all(&data).expect("data folder");
    let held = fs::File::create(data.join("sperre")).expect("lock file of the store");
    held.lock().expect("the test holds the lock of the store");
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for id in ["A-101", "A-103"] {
            let (sender, live, stored) = (sender.clone(), &first, &stored);
            scope.spawn(move || {
                let reply = live.submit("/vorgaenge", &format!("id={id}"));
                let saved = fs::read_to_string(stored).unwrap_or_default();
                sender.send((id, reply, saved)).expect("result of a client");
            });
        }
        for _ in 0..2 {
            first.logged("/vorgaenge waits for a file lock");
        }
        assert!(
            receiver.try_recv().is_err(),
            "a POST was answered while the store was locked"
        );
        assert!(
            !stored.exists(),
            "something was stored under the lock of the test"
        );
        held.unlock().expect("the test releases the lock");
    });
    drop(sender);
    let mut answered: Vec<(&str, Reply, String)> = receiver.iter().collect();
    answered.sort_by_key(|(id, ..)| *id);
    assert_eq!(answered.len(), 2);
    for (id, reply, saved) in &answered {
        Live::answers(reply, natively(ablage::abschliessen(&native, id)), id);
        assert_eq!(reply.status, 303, "{id}");
        assert!(
            saved.lines().any(|line| line == *id),
            "{id} was confirmed before it was stored: {saved:?}"
        );
    }
    Live::answers(
        &first.get("/vorgaenge?erledigt=A-103"),
        natively(ablage::liste(&native, Some("A-103"))),
        "confirmation",
    );
    let again = first.submit("/vorgaenge", "id=A-101");
    Live::answers(
        &again,
        natively(ablage::abschliessen(&native, "A-101")),
        "repeated POST",
    );
    let before = fs::read_to_string(&stored).expect("stored cases");
    let mut lines: Vec<&str> = before.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, ["A-101", "A-103"], "{before:?}");
    first.stop();
    let second = first.resumed();
    let listed = second.get("/vorgaenge");
    Live::answers(
        &listed,
        natively(ablage::liste(&native, None)),
        "after the restart",
    );
    for line in [
        "<strong>A-101</strong> Angebot prüfen: erledigt</li>",
        "<strong>A-103</strong> Termin bestätigen: erledigt</li>",
        "<strong>A-102</strong> Rechnung senden: offen",
    ] {
        assert!(listed.body.contains(line), "{line}: {}", listed.body);
    }
    for folder in [&data, &native] {
        fs::set_permissions(folder, fs::Permissions::from_mode(0o555)).expect("read-only");
    }
    assert!(
        fs::write(data.join("probe"), "x").is_err(),
        "this user may write into a read-only folder, as root may: run the test as an ordinary user"
    );
    let failed = second.submit("/vorgaenge", "id=A-102");
    Live::answers(
        &failed,
        natively(ablage::abschliessen(&native, "A-102")),
        "failed write",
    );
    assert_eq!(failed.status, 500);
    assert_eq!(failed.header("x-rusterpret-error"), "");
    assert!(
        failed.body.contains("Nicht gespeichert") && failed.body.contains("os error 13"),
        "{}",
        failed.body
    );
    Live::answers(
        &second.get("/vorgaenge"),
        natively(ablage::liste(&native, None)),
        "readable after the failed write",
    );
    assert_eq!(fs::read_to_string(&stored).expect("stored cases"), before);
    for folder in [&data, &native] {
        fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).expect("writable");
    }
    Live::answers(
        &second.submit("/vorgaenge", "id=A-102"),
        natively(ablage::abschliessen(&native, "A-102")),
        "stored once the folder is writable again",
    );
    Live::answers(
        &second.get("/vorgaenge"),
        natively(ablage::liste(&native, None)),
        "all three stored",
    );
}

#[test]
fn the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes() {
    let source = "pub fn run() -> String {\n    let here = std::env::current_dir().unwrap();\n    let absolute = std::path::absolute(\"x\").unwrap();\n    format!(\"{} {}\", here.display(), absolute.display())\n}\n";
    let directory = Live::directory("deep");
    let mut site = directory.join("site");
    for part in ["a", "b", "c"] {
        site.push(part.repeat(200));
    }
    Live::put(&site.join("index.rs"), source.as_bytes());
    let mut command = Live::server();
    command.current_dir(&site).args(["--port", "0"]);
    let live = Live::launch(command, directory, site.join("index.rs"));
    let real = fs::canonicalize(&site).expect("the site");
    assert!(real.as_os_str().len() > 512, "{}", real.display());
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body),
        (
            200,
            format!("{} {}", real.display(), real.join("x").display())
        )
    );
}

struct Swap;

struct Turn<'a> {
    when: &'a dyn Fn(&str) -> bool,
    target: &'a Path,
    kept: &'a str,
}

impl Swap {
    const SOURCE: &'static str = "pub fn run() -> String {\n    format!(\"{:?}\", std::fs::remove_dir_all(\"baum\").map_err(|error| error.kind()))\n}\n";

    fn live(name: &str, gate: &Gate) -> Live {
        Live::gated(
            name,
            &[("index.rs", Live::DOUBLED), ("loeschen.rs", Self::SOURCE)],
            gate,
        )
    }

    fn plant(folder: &Path) {
        for name in ["tief", "zwei"] {
            fs::create_dir_all(folder.join(name)).expect("folder");
        }
        fs::write(folder.join("x.txt"), "x").expect("file");
        fs::write(folder.join("tief/y.txt"), "y").expect("file");
        fs::write(folder.join("zwei/z.txt"), "z").expect("file");
    }

    fn snapshot(folder: &Path) -> Vec<(String, u64, SystemTime)> {
        let mut found = Vec::new();
        let mut open = vec![folder.to_path_buf()];
        while let Some(next) = open.pop() {
            for entry in fs::read_dir(&next).expect("listing") {
                let path = entry.expect("entry").path();
                let data = fs::symlink_metadata(&path).expect("metadata");
                if data.is_dir() {
                    open.push(path.clone());
                }
                let name = path
                    .strip_prefix(folder)
                    .expect("inside")
                    .display()
                    .to_string();
                found.push((name, data.len(), data.modified().expect("time")));
            }
        }
        found.sort();
        found
    }

    fn removed(live: &Live, gate: &Gate, swap: Option<Turn<'_>>) -> (Reply, Vec<String>) {
        Self::plant(&live.site("baum/a"));
        fs::write(live.site("baum/b.txt"), "b").expect("file in the tree");
        thread::scope(|scope| {
            let reply = scope.spawn(|| live.get("/loeschen"));
            let mut seen = Vec::new();
            let mut swap = swap;
            while !reply.is_finished() {
                let Some(held) = gate.within(Duration::from_millis(10)) else {
                    continue;
                };
                let announced = ["folder ", "unlink ", "rmdir "];
                if !announced.iter().any(|kind| held.page.starts_with(kind)) {
                    held.release();
                    continue;
                }
                seen.push(held.page.clone());
                if let Some(turn) = swap.take_if(|turn| (turn.when)(&held.page)) {
                    fs::rename(live.site("baum/a"), live.site(turn.kept)).expect("moved away");
                    std::os::unix::fs::symlink(turn.target, live.site("baum/a"))
                        .expect("a link in the place of the folder");
                }
                held.release();
            }
            (reply.join().expect("request"), seen)
        })
    }

    fn bound() -> bool {
        use std::os::unix::fs::MetadataExt;
        static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let work =
            std::env::temp_dir().join(format!("rusterpret-bound-{}-{call}", std::process::id()));
        let (first, second) = (work.join("first"), work.join("second"));
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&first).expect("folder");
        fs::write(first.join("opened.txt"), "").expect("file");
        let open = fs::File::open(&first).expect("the open folder");
        fs::rename(&first, &second).expect("moved");
        fs::create_dir_all(&first).expect("a new folder in its place");
        fs::write(first.join("other.txt"), "").expect("file");
        let number = std::os::fd::AsRawFd::as_raw_fd(&open);
        let data = open.metadata().expect("metadata of the open folder");
        let ways = [
            format!("/proc/self/fd/{number}"),
            format!("/.vol/{}/{}", data.dev(), data.ino()),
        ];
        let bound = ways.iter().any(|way| {
            fs::read_dir(way).is_ok_and(|listing| {
                listing
                    .flatten()
                    .any(|entry| entry.file_name() == "opened.txt")
            })
        });
        drop(open);
        let _ = fs::remove_dir_all(&work);
        bound
    }

    fn names(entries: &[(String, u64, SystemTime)]) -> Vec<String> {
        entries.iter().map(|(name, ..)| name.clone()).collect()
    }

    fn checked(live: &Live, gate: &Gate, when: &dyn Fn(&str) -> bool, late: bool) {
        let inside = live.site("anders");
        let outside = live.directory.join("aussen");
        let planted = ["tief", "tief/y.txt", "x.txt", "zwei", "zwei/z.txt"].map(String::from);
        for (target, kept) in [
            (inside.as_path(), "weg-innen"),
            (outside.as_path(), "weg-aussen"),
        ] {
            Self::plant(target);
            let before = Self::snapshot(target);
            let turn = Turn { when, target, kept };
            let (reply, seen) = Self::removed(live, gate, Some(turn));
            let after = Self::snapshot(target);
            let moved = Self::snapshot(&live.site(kept));
            let linked =
                fs::symlink_metadata(live.site("baum/a")).is_ok_and(|data| data.is_symlink());
            let state = format!(
                "events {seen:?}\ntarget before {before:?}\ntarget after {after:?}\nmoved folder after {moved:?}\nlink left {linked}\nanswer {} {:?}",
                reply.status, reply.body
            );
            eprintln!("{kept}, bound {}:\n{state}", Self::bound());
            assert_eq!(
                after, before,
                "the target of the link keeps every entry and every time\n{state}"
            );
            let swapped = seen
                .iter()
                .position(|line| when(line))
                .unwrap_or(seen.len());
            let by_path = !Self::bound()
                && seen[swapped..]
                    .iter()
                    .any(|line| line.starts_with("folder baum/a/"));
            let removed: Vec<&str> = seen
                .iter()
                .filter_map(|line| {
                    line.strip_prefix("unlink baum/a/")
                        .or_else(|| line.strip_prefix("rmdir baum/a/"))
                })
                .collect();
            let left: Vec<String> = match late {
                true => planted
                    .iter()
                    .filter(|name| !removed.contains(&name.as_str()))
                    .cloned()
                    .collect(),
                false => planted.to_vec(),
            };
            assert_eq!(
                Self::names(&moved),
                left,
                "the folder that was open loses exactly the entries removed through its descriptor, and the folder moved away before it was opened loses nothing\n{state}"
            );
            assert_eq!(
                linked, late,
                "native Rust removes a link it finds where it opens a folder, and fails on a link where it removes the folder it emptied\n{state}"
            );
            match (late, by_path) {
                (true, true) => {
                    assert_eq!(
                        (reply.status, reply.header("x-rusterpret-error")),
                        (501, "unsupported"),
                        "where no listing can be bound to an open folder, a folder below the swapped one is listed by its path, which leads elsewhere now\n{state}"
                    );
                    assert!(
                        reply.body.contains(
                            "after it was moved or replaced while the program held it open"
                        ),
                        "{state}"
                    );
                }
                (true, false) => assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, "Err(NotADirectory)"),
                    "the result native Rust gives, from the code of its remove_dir_all\n{state}"
                ),
                (false, _) => assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, "Ok(())"),
                    "the result native Rust gives, from the code of its remove_dir_all\n{state}"
                ),
            }
            let _ = fs::remove_dir_all(live.site("baum"));
            fs::remove_dir_all(live.site(kept)).expect("the moved folder");
        }
    }
}

#[test]
fn remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened() {
    let gate = Gate::open();
    let live = Swap::live("swap-open", &gate);
    let (reply, seen) = Swap::removed(&live, &gate, None);
    assert_eq!((reply.status, reply.body.as_str()), (200, "Ok(())"));
    let mut folders: Vec<&String> = seen
        .iter()
        .filter(|line| line.starts_with("folder "))
        .collect();
    folders.sort();
    assert_eq!(
        folders,
        [
            "folder baum",
            "folder baum/a",
            "folder baum/a/tief",
            "folder baum/a/zwei"
        ],
        "the library of the page takes the portable way that opens every folder by its path: {seen:?}"
    );
    for line in [
        "unlink baum/a/x.txt",
        "unlink baum/a/tief/y.txt",
        "rmdir baum/a/tief",
        "unlink baum/a/zwei/z.txt",
        "rmdir baum/a/zwei",
        "rmdir baum/a",
        "unlink baum/b.txt",
        "rmdir baum",
    ] {
        assert!(seen.iter().any(|seen| seen == line), "{line}: {seen:?}");
    }
    assert!(fs::symlink_metadata(live.site("baum")).is_err());
    Swap::checked(&live, &gate, &|line: &str| line == "folder baum/a", false);
}

#[test]
fn remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened() {
    let gate = Gate::open();
    let live = Swap::live("swap-late", &gate);
    Swap::checked(
        &live,
        &gate,
        &|line: &str| line.starts_with("unlink baum/a/") || line.starts_with("rmdir baum/a/"),
        true,
    );
}

struct Border;

impl Border {
    const CALLS: [&'static str; 24] = [
        "lesen",
        "zurueck",
        "absolut",
        "schreiben",
        "anlegen",
        "anhaengen",
        "status",
        "linkstatus",
        "liste",
        "eintraege",
        "kanonisch",
        "rechte",
        "verweis_lesen",
        "verweis_machen",
        "hart",
        "ordner",
        "ordner_modus",
        "ordner_weg",
        "loeschen",
        "umbenennen",
        "kopieren",
        "alles_weg",
        "wechsel",
        "zeiten",
    ];
    const UNBOUND: [&'static str; 7] = [
        "linkstatus",
        "kanonisch",
        "rechte",
        "verweis_lesen",
        "verweis_machen",
        "hart",
        "ordner_modus",
    ];
    const NAMELESS: &'static str = "names no file relative to an open folder";
    const REPLACED: &'static str = "after it was moved or replaced while the program held it open";
    const MAIN: &'static str = "\nfn main() {\n    let call = std::env::args().nth(1).unwrap_or_default();\n    print!(\"{}\", run(&call));\n}\n";

    fn plant(folder: &Path, outer: bool) {
        use std::os::unix::fs::PermissionsExt;
        if fs::symlink_metadata(folder).is_ok_and(|data| data.is_symlink()) {
            fs::remove_file(folder).expect("the link of an earlier run");
        }
        let _ = fs::remove_dir_all(folder);
        for name in ["unter", "leer"] {
            fs::create_dir_all(folder.join(name)).expect("folder");
        }
        let text = match outer {
            true => "draußen",
            false => "alt",
        };
        fs::write(folder.join("datei.txt"), text).expect("file");
        fs::set_permissions(folder.join("datei.txt"), fs::Permissions::from_mode(0o644))
            .expect("mode");
        fs::write(folder.join("unter/a.txt"), "a").expect("file");
        fs::write(folder.join("unter/b.txt"), "bb").expect("file");
        if outer {
            fs::write(folder.join("unter/c.txt"), "ccc").expect("file");
        }
        std::os::unix::fs::symlink("datei.txt", folder.join("verweis")).expect("link");
    }

    fn state(folder: &Path, times: bool) -> Vec<String> {
        use std::os::unix::fs::MetadataExt;
        let mut found = Vec::new();
        let mut open = vec![folder.to_path_buf()];
        while let Some(next) = open.pop() {
            let Ok(listing) = fs::read_dir(&next) else {
                continue;
            };
            for entry in listing {
                let path = entry.expect("entry").path();
                let data = fs::symlink_metadata(&path).expect("metadata");
                let name = path.strip_prefix(folder).expect("inside").display();
                let what = match data.file_type() {
                    kind if kind.is_symlink() => {
                        format!("link {}", fs::read_link(&path).expect("link").display())
                    }
                    kind if kind.is_dir() => {
                        open.push(path.clone());
                        String::from("folder")
                    }
                    _ => format!("file {:?}", fs::read_to_string(&path).unwrap_or_default()),
                };
                let mut line = format!("{name} {:o} {what}", data.mode() & 0o7777);
                if times {
                    line.push_str(&format!(" {} {}", data.mtime(), data.mtime_nsec()));
                }
                found.push(line);
            }
        }
        found.sort();
        found
    }

    fn native(binary: &Path, work: &Path, call: &str) -> (String, Vec<String>) {
        let folder = work.join("folder");
        Self::plant(&folder.join("tor"), false);
        let ran = Command::new(binary)
            .arg(call)
            .current_dir(&folder)
            .output()
            .expect("the native program must run");
        assert!(ran.status.success(), "{call}");
        let answer = Foreign::expected(&String::from_utf8_lossy(&ran.stdout));
        (answer, Self::state(&folder.join("tor"), false))
    }

    fn prepared(live: &Live, outside: &Path) {
        Self::plant(&live.site("tor"), false);
        Self::plant(outside, true);
        let _ = fs::remove_dir_all(live.site("tor-weg"));
    }

    fn served(
        live: &Live,
        gate: &Gate,
        outside: &Path,
        call: &str,
        swap: Option<usize>,
    ) -> (Reply, Vec<String>) {
        thread::scope(|scope| {
            let reply = scope.spawn(|| live.get(&format!("/grenze?call={call}")));
            let mut seen = Vec::new();
            while !reply.is_finished() {
                let Some(held) = gate.within(Duration::from_millis(10)) else {
                    continue;
                };
                if let Some(path) = held.page.strip_prefix("checked ") {
                    match swap == Some(seen.len()) {
                        true => {
                            fs::rename(live.site("tor"), live.site("tor-weg")).expect("moved away");
                            std::os::unix::fs::symlink(outside, live.site("tor"))
                                .expect("a link in the place of the folder");
                            seen.push(format!("{path}, then swapped"));
                        }
                        false => seen.push(path.to_owned()),
                    }
                }
                held.release();
            }
            (reply.join().expect("request"), seen)
        })
    }
}

#[test]
fn a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside() {
    let gate = Gate::open();
    let work = Live::directory("border-native");
    let binary = Process::built("border.rs", Live::BORDER, Border::MAIN, &work);
    let files = [("index.rs", Live::DOUBLED), ("grenze.rs", Live::BORDER)];
    let bound = Swap::bound();
    eprintln!("bound {bound}");
    for (name, options) in [
        ("border", &["--port", "0"][..]),
        ("border-api", &["--port", "0", "--api"][..]),
    ] {
        let live = Live::behind(name, &files, &gate, options);
        let outside = live.directory.join("aussen");
        for call in Border::CALLS {
            let (native, natively) = Border::native(&binary, &work, call);
            Border::prepared(&live, &outside);
            let (dry, checked) = Border::served(&live, &gate, &outside, call, None);
            eprintln!(
                "{name} {call}: checked {checked:?}, answer {} {:?}",
                dry.status, dry.body
            );
            let unbound = !bound && Border::UNBOUND.contains(&call);
            match unbound {
                true => assert!(
                    dry.status == 501 && dry.body.contains(Border::NAMELESS),
                    "{name} {call}: where no path names a file in an open folder, the call is refused: {}",
                    dry.body
                ),
                false => assert_eq!(
                    (dry.status, dry.body.as_str()),
                    (200, native.as_str()),
                    "{name} {call}: without a swap the page answers as the native program"
                ),
            }
            if unbound && checked.is_empty() {
                continue;
            }
            assert!(!checked.is_empty(), "{name} {call}: no path was checked");
            for at in 0..checked.len() {
                Border::prepared(&live, &outside);
                let before = Border::state(&outside, true);
                let (reply, seen) = Border::served(&live, &gate, &outside, call, Some(at));
                let after = Border::state(&outside, true);
                let moved = Border::state(&live.site("tor-weg"), false);
                let linked = fs::read_link(live.site("tor")).ok();
                let state = format!(
                    "{name} {call}, swapped at check {at}:\nevents {seen:?}\noutside before {before:?}\noutside after {after:?}\nmoved folder {moved:?}\nnative folder {natively:?}\nlink {linked:?}\nanswer {} {:?}\nnative answer {native:?}",
                    reply.status, reply.body
                );
                eprintln!("{state}");
                assert_eq!(
                    after, before,
                    "nothing outside the served folder changes\n{state}"
                );
                assert_eq!(
                    linked.as_deref(),
                    Some(outside.as_path()),
                    "the link the test put in place stays\n{state}"
                );
                match (reply.status, at + 1 == checked.len()) {
                    (501, _)
                        if !bound
                            && (reply.body.contains(Border::NAMELESS)
                                || reply.body.contains(Border::REPLACED)) => {}
                    (200, _) if !unbound => {
                        assert_eq!(
                            reply.body, native,
                            "the call worked on in the folder it checked, as natively before the swap\n{state}"
                        );
                        assert_eq!(
                            moved, natively,
                            "the folder that was moved away holds what the native call leaves\n{state}"
                        );
                    }
                    (501, false) => {
                        assert_eq!(reply.header("x-rusterpret-error"), "unsupported", "{state}");
                        assert!(
                            reply.body.contains("which lies outside the served folder"),
                            "a later path of the same call meets the link and is refused\n{state}"
                        );
                    }
                    _ => panic!(
                        "after the last check the call is used where it was checked\n{state}"
                    ),
                }
            }
        }
    }
}

#[test]
fn a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it() {
    let gate = Gate::open();
    let files = [("index.rs", Live::DOUBLED), ("grenze.rs", Live::BORDER)];
    let live = Live::behind("climb", &files, &gate, &["--port", "0"]);
    let away = live.directory.join("draussen");
    Border::plant(&live.site("tor"), false);
    let (reply, seen) = thread::scope(|scope| {
        let reply = scope.spawn(|| live.get("/grenze?call=wechsel"));
        let mut seen: Vec<String> = Vec::new();
        while !reply.is_finished() {
            let Some(held) = gate.within(Duration::from_millis(10)) else {
                continue;
            };
            if let Some(path) = held.page.strip_prefix("checked ") {
                if seen.is_empty() {
                    fs::rename(live.site("tor"), &away).expect("moved out of the served folder");
                }
                seen.push(path.to_owned());
            }
            held.release();
        }
        (reply.join().expect("request"), seen)
    });
    let moved = Border::state(&away, false);
    let state = format!(
        "events {seen:?}\nmoved folder {moved:?}\nanswer {} {:?}",
        reply.status, reply.body
    );
    eprintln!("{state}");
    assert_eq!(
        seen.first().map(String::as_str),
        Some("tor/unter"),
        "{state}"
    );
    assert_eq!(
        fs::read_to_string(away.join("datei.txt")).expect("the moved file"),
        "alt",
        "{state}"
    );
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "a page that works in a folder moved out of the served folder cannot go up from it\n{state}"
    );
    assert!(
        reply
            .body
            .contains("the program reached the file \"tor/unter/../datei.txt\", which lies outside the served folder"),
        "{state}"
    );
}

struct Operations;

impl Operations {
    const CALLS: [(&'static str, &'static str); 15] = [
        ("read", r#"{"file":"tor/datei.txt"}"#),
        ("read", r#"{"file":"tor/verweis"}"#),
        ("write", r#"{"file":"tor/datei.txt","content":"neu"}"#),
        ("write", r#"{"file":"tor/neu.txt","content":"neu"}"#),
        ("write", r#"{"file":"tor/tief/neu.txt","content":"neu"}"#),
        ("write", r#"{"file":"tor/unter/a.txt","content":"neu"}"#),
        (
            "move",
            r#"{"from":"tor/datei.txt","to":"tor/unter/datei.txt"}"#,
        ),
        ("move", r#"{"from":"tor/unter","to":"tor/oben"}"#),
        (
            "move",
            r#"{"from":"tor/datei.txt","to":"tor/neu/datei.txt"}"#,
        ),
        ("move", r#"{"from":"tor/datei.txt","to":"kopie.txt"}"#),
        ("move", r#"{"from":"oben.txt","to":"tor/oben.txt"}"#),
        ("remove", r#"{"file":"tor/datei.txt"}"#),
        ("remove", r#"{"file":"tor/verweis"}"#),
        ("remove", r#"{"file":"tor/leer"}"#),
        ("remove", r#"{"file":"tor/unter/a.txt"}"#),
    ];
    const WAYS: [&'static str; 3] = ["api", "mcp-http", "mcp-stdio"];

    const REFUSALS: [(&'static str, &'static str, u16, &'static str); 15] = [
        (
            "write",
            r#"{"file":"lose/neu.txt","content":"x"}"#,
            403,
            "lose/neu.txt is not a file this server may touch",
        ),
        (
            "write",
            r#"{"file":"zeiger","content":"Text"}"#,
            403,
            "zeiger is not a file this server may touch",
        ),
        (
            "read",
            r#"{"file":"zeiger"}"#,
            403,
            "zeiger is not a file this server may touch",
        ),
        (
            "move",
            r#"{"from":"quelllink","to":".versteckt"}"#,
            400,
            "quelllink is a link, and `move` moves no links: where a link leads depends on where it lies",
        ),
        (
            "move",
            r#"{"from":"fehlt.txt","to":"zeiger"}"#,
            403,
            "zeiger is not a file this server may touch",
        ),
        (
            "move",
            r#"{"from":"quelle.txt","to":"zeiger"}"#,
            403,
            "zeiger is not a file this server may touch",
        ),
        (
            "read",
            r#"{"file":"datei.txt/x"}"#,
            404,
            "there is no file datei.txt/x",
        ),
        (
            "move",
            r#"{"from":"datei.txt/x","to":"anders.txt"}"#,
            404,
            "there is no file datei.txt/x",
        ),
        (
            "remove",
            r#"{"file":"datei.txt/x"}"#,
            404,
            "there is no file datei.txt/x",
        ),
        (
            "write",
            r#"{"file":"datei.txt/x.txt","content":"x"}"#,
            500,
            "datei.txt/x.txt cannot be written: File exists (os error 17)",
        ),
        (
            "write",
            r#"{"file":"datei.txt/a/x.txt","content":"x"}"#,
            500,
            "datei.txt/a/x.txt cannot be written: Not a directory (os error 20)",
        ),
        (
            "remove",
            r#"{"file":"lose/x"}"#,
            403,
            "lose/x is not a file this server may touch",
        ),
        (
            "move",
            r#"{"from":"lose/x","to":"anders.txt"}"#,
            403,
            "lose/x is not a file this server may touch",
        ),
        (
            "move",
            r#"{"from":"quelle.txt","to":"ziel"}"#,
            403,
            "ziel is not a file this server may touch",
        ),
        (
            "move",
            r#"{"from":"fehlt.txt","to":"ziel"}"#,
            403,
            "ziel is not a file this server may touch",
        ),
    ];

    fn refusals(live: &Live) {
        use std::os::unix::fs::PermissionsExt;
        std::os::unix::fs::symlink("fehlt", live.site("lose")).expect("a link that leads nowhere");
        std::os::unix::fs::symlink("neu.txt", live.site("zeiger"))
            .expect("a link to a missing file");
        std::os::unix::fs::symlink("quelle.txt", live.site("quelllink")).expect("a link to a file");
        fs::write(live.site(".probe"), "versteckt").expect("a hidden file");
        std::os::unix::fs::symlink(".probe", live.site("ziel")).expect("a link to a hidden file");
        fs::write(live.site("datei.txt"), "inhalt").expect("file");
        fs::write(live.site("quelle.txt"), "quelle").expect("file");
        let closed = live.site("geschlossen.txt");
        fs::write(&closed, "vier").expect("file");
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).expect("mode");
        let before = Border::state(&live.site(""), true);
        for (tool, arguments, status, message) in Self::REFUSALS {
            let reply = live.api(tool, arguments);
            let after = Border::state(&live.site(""), true);
            let report = format!(
                "{tool} {arguments}: {} {}\nfolder before {before:?}\nfolder after {after:?}",
                reply.status, reply.body
            );
            eprintln!("{report}");
            assert_eq!(
                after, before,
                "a refused operation changes nothing\n{report}"
            );
            assert_eq!(
                (reply.status, Wire::text(&reply.body, "message").as_str()),
                (status, message),
                "the answer of 0.1.11\n{report}"
            );
        }
        let described = live.api("describe", r#"{"page":"/geschlossen.txt"}"#);
        let delivered = live.get("/geschlossen.txt");
        let readable = fs::read(&closed).is_ok();
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o644)).expect("mode");
        if readable {
            eprintln!(
                "skipped the file of mode 000: this test runs with the rights of root, which read it"
            );
            return;
        }
        assert_eq!(described.status, 200, "{}", described.body);
        assert!(
            described.body.contains("\"bytes\":4"),
            "the size of a file that may not be read: {}",
            described.body
        );
        assert_eq!(delivered.status, 404, "{}", delivered.body);
    }

    fn prepared(site: &Path, outside: &Path) {
        Border::plant(&site.join("tor"), false);
        Border::plant(outside, true);
        let _ = fs::remove_dir_all(site.join("tor-weg"));
        let _ = fs::remove_file(site.join("kopie.txt"));
        fs::write(site.join("oben.txt"), "oben").expect("file");
    }

    fn site(site: &Path) -> Vec<String> {
        let mut found: Vec<String> = Border::state(site, false)
            .into_iter()
            .filter(|line| !(line.starts_with("tor ") && line.contains(" link ")))
            .map(|line| match line.strip_prefix("tor-weg") {
                Some(rest) => format!("tor{rest}"),
                None => line,
            })
            .collect();
        found.sort();
        found
    }

    fn partial(before: &[String], after: &[String], arguments: &str) -> bool {
        let path = ["file", "to"]
            .into_iter()
            .find(|name| arguments.contains(&format!("\"{name}\":")))
            .map(|name| Wire::text(arguments, name));
        let made = |line: &&String| {
            let name = line.split(' ').next().unwrap_or_default();
            line.ends_with(" folder")
                && path
                    .as_ref()
                    .is_some_and(|path| path.starts_with(&format!("{name}/")))
        };
        before.iter().all(|line| after.contains(line))
            && after
                .iter()
                .filter(|line| !before.contains(line))
                .all(|line| made(&line))
    }

    fn told(reply: &str) -> (bool, String) {
        (
            !reply.contains(",\"isError\":true"),
            Wire::steady(&Wire::returned(reply)),
        )
    }

    fn asked(
        way: &str,
        live: &Live,
        pipe: &Mutex<Pipe>,
        id: u32,
        tool: &str,
        arguments: &str,
    ) -> (bool, String) {
        match way {
            "api" => {
                let reply = live.api(tool, arguments);
                (reply.status == 200, Wire::steady(&reply.body))
            }
            "mcp-http" => {
                let headers = [
                    Wire::VERSION,
                    ("Mcp-Method", "tools/call"),
                    ("Mcp-Name", tool),
                ];
                let reply = live.mcp(&headers, &Wire::call(id, tool, arguments, true));
                assert_eq!(reply.status, 200, "{tool} {arguments}: {}", reply.body);
                Self::told(&reply.body)
            }
            _ => {
                let mut pipe = pipe.lock().expect("pipe");
                Self::told(&pipe.ask(&Wire::call(id, tool, arguments, false)))
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn served(
        way: &str,
        live: &Live,
        pipe: &Mutex<Pipe>,
        gate: &Gate,
        site: &Path,
        outside: &Path,
        call: (u32, &str, &str),
        swap: Option<usize>,
    ) -> ((bool, String), Vec<String>) {
        let (id, tool, arguments) = call;
        thread::scope(|scope| {
            let reply = scope.spawn(|| Self::asked(way, live, pipe, id, tool, arguments));
            let mut seen = Vec::new();
            while !reply.is_finished() {
                let Some(held) = gate.within(Duration::from_millis(10)) else {
                    continue;
                };
                if let Some(path) = held.page.strip_prefix("checked ") {
                    match swap == Some(seen.len()) {
                        true => {
                            fs::rename(site.join("tor"), site.join("tor-weg")).expect("moved away");
                            std::os::unix::fs::symlink(outside, site.join("tor"))
                                .expect("a link in the place of the folder");
                            seen.push(format!("{path}, then swapped"));
                        }
                        false => seen.push(path.to_owned()),
                    }
                }
                held.release();
            }
            (reply.join().expect("request"), seen)
        })
    }
}

#[test]
fn an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use()
 {
    let gate = Gate::open();
    let files = [("index.rs", Live::DOUBLED)];
    let live = Live::behind("operations", &files, &gate, &["--port", "0", "--api"]);
    let pipe = Mutex::new(Pipe::behind("operations-pipe", &files, &gate));
    let piped = pipe.lock().expect("pipe").site.clone();
    let mut agreed: Vec<(bool, String)> = Vec::new();
    let (mut id, mut runs, mut refused) = (0, 0, 0);
    for way in Operations::WAYS {
        let site = match way {
            "mcp-stdio" => piped.clone(),
            _ => live.site(""),
        };
        let outside = site.parent().expect("folder").join("aussen");
        for (number, (tool, arguments)) in Operations::CALLS.into_iter().enumerate() {
            Operations::prepared(&site, &outside);
            let untouched = Operations::site(&site);
            id += 1;
            let ((dry, checked), expected) = (
                Operations::served(
                    way,
                    &live,
                    &pipe,
                    &gate,
                    &site,
                    &outside,
                    (id, tool, arguments),
                    None,
                ),
                Operations::site(&site),
            );
            eprintln!("{way} {tool} {arguments}: checked {checked:?}, answer {dry:?}");
            assert!(
                dry.0,
                "{way} {tool} {arguments}: without a swap the operation works: {dry:?}"
            );
            if tool == "read" {
                assert_eq!(
                    expected, untouched,
                    "{way} {tool} {arguments}: a read changes nothing"
                );
            }
            match agreed.get(number) {
                Some(first) => assert_eq!(
                    &dry, first,
                    "{way} {tool} {arguments}: the three ways answer alike"
                ),
                None => agreed.push(dry.clone()),
            }
            assert!(
                !checked.is_empty(),
                "{way} {tool} {arguments}: no path was checked"
            );
            for at in 0..checked.len() {
                Operations::prepared(&site, &outside);
                let before = Border::state(&outside, true);
                id += 1;
                let (answer, seen) = Operations::served(
                    way,
                    &live,
                    &pipe,
                    &gate,
                    &site,
                    &outside,
                    (id, tool, arguments),
                    Some(at),
                );
                let after = Border::state(&outside, true);
                let state = Operations::site(&site);
                let linked = fs::read_link(site.join("tor")).ok();
                let report = format!(
                    "{way} {tool} {arguments}, swapped at check {at}:\nevents {seen:?}\noutside before {before:?}\noutside after {after:?}\nsite {state:?}\nsite without a swap {expected:?}\nlink {linked:?}\nanswer {answer:?}\nanswer without a swap {dry:?}"
                );
                eprintln!("{report}");
                assert!(
                    seen.get(at)
                        .is_some_and(|event| event.ends_with(", then swapped")),
                    "the swap happened at the check it was meant for\n{report}"
                );
                eprintln!(
                    "SUMMARY {way} {tool} {arguments} at {at}: {} outside, {} answer, {answer:?}",
                    if after == before { "kept" } else { "LEAK" },
                    if answer == dry { "same" } else { "OTHER" },
                );
                runs += 1;
                assert_eq!(
                    after, before,
                    "nothing outside the served folder changes\n{report}"
                );
                assert_eq!(
                    linked.as_deref(),
                    Some(outside.as_path()),
                    "the link the test put in place stays\n{report}"
                );
                match (answer.0, at + 1 == checked.len()) {
                    (true, _) => {
                        assert_eq!(
                            answer, dry,
                            "the operation worked where it checked, as before the swap\n{report}"
                        );
                        assert_eq!(
                            state, expected,
                            "the folder moved away holds what the operation leaves without a swap\n{report}"
                        );
                    }
                    (false, false) => {
                        refused += 1;
                        assert!(
                            Operations::partial(&untouched, &state, arguments),
                            "a refused operation leaves the served folder as it was, but for the folders it made on its path before the swap\nfolder before the operation {untouched:?}\n{report}"
                        );
                        assert!(
                            answer.1.contains("\"kind\":\"denied\""),
                            "a later path of the operation meets the link and is refused\n{report}"
                        );
                    }
                    (false, true) => panic!(
                        "after the last check the operation is used where it was checked\n{report}"
                    ),
                }
            }
        }
    }
    eprintln!(
        "{runs} swaps, {refused} refused at a later path, the others used where they were checked"
    );
}

struct Reads;

impl Reads {
    const MODULE: &'static str =
        "pub fn run() -> String {\n    String::from(include_str!(\"tor/datei.txt\"))\n}\n";
    const INSIDE: &'static str = "pub fn run() -> String {\n    String::from(\"innen\")\n}\n";
    const OUTSIDE: &'static str = "pub fn run() -> String {\n    String::from(\"draußen\")\n}\n";
    const ASKED: [(&'static str, &'static str); 5] = [
        ("", "/tor/datei.txt"),
        ("", "/tor/seite"),
        ("", "/modul"),
        ("get", r#"{"address":"/tor/datei.txt"}"#),
        ("describe", r#"{"page":"/tor/datei.txt"}"#),
    ];
    const CHECKED: [&'static [&'static str]; 5] = [
        &["tor/datei.txt"],
        &["tor/seite.rs"],
        &["modul.rs", "/tor/datei.txt"],
        &["tor/datei.txt"],
        &["tor/datei.txt"],
    ];
    const SWAPPED: [&'static [(u16, &'static str)]; 5] = [
        &[(404, "Not found: /tor/datei.txt")],
        &[(500, "rusterpret: cannot read tor/seite.rs: ")],
        &[
            (
                500,
                "couldn't read `tor/datei.txt`: the file is not one the interface for programs can read",
            ),
            (200, "alt"),
        ],
        &[(
            200,
            "{\"status\":404,\"content_type\":\"text/plain; charset=utf-8\",\"headers\":{},\"body\":\"Not found: /tor/datei.txt\"",
        )],
        &[(
            404,
            "{\"error\":{\"kind\":\"missing\",\"message\":\"Not found: /tor/datei.txt\"}}",
        )],
    ];

    fn prepared(live: &Live, outside: &Path, run: usize) {
        Border::plant(&live.site("tor"), false);
        fs::write(live.site("tor/seite.rs"), Self::INSIDE).expect("page");
        Border::plant(outside, true);
        fs::write(outside.join("seite.rs"), Self::OUTSIDE).expect("page outside");
        let _ = fs::remove_dir_all(live.site("tor-weg"));
        fs::write(live.site("modul.rs"), format!("{}// {run}\n", Self::MODULE)).expect("page");
    }

    fn asked(live: &Live, (tool, target): (&str, &str)) -> (u16, String) {
        let reply = match tool {
            "" => live.get(target),
            tool => live.api(tool, target),
        };
        (reply.status, reply.body)
    }

    fn served(
        live: &Live,
        gate: &Gate,
        outside: &Path,
        asked: (&str, &str),
        swap: Option<usize>,
    ) -> ((u16, String), Vec<String>) {
        thread::scope(|scope| {
            let reply = scope.spawn(|| Self::asked(live, asked));
            let mut seen = Vec::new();
            while !reply.is_finished() {
                let Some(held) = gate.within(Duration::from_millis(10)) else {
                    continue;
                };
                let read = held
                    .page
                    .strip_prefix("read ")
                    .or_else(|| held.page.strip_prefix("checked "));
                if let Some(path) = read {
                    match swap == Some(seen.len()) {
                        true => {
                            fs::rename(live.site("tor"), live.site("tor-weg")).expect("moved away");
                            std::os::unix::fs::symlink(outside, live.site("tor"))
                                .expect("a link in the place of the folder");
                            seen.push(format!("{path}, then swapped"));
                        }
                        false => seen.push(path.to_owned()),
                    }
                }
                held.release();
            }
            (reply.join().expect("request"), seen)
        })
    }
}

#[test]
fn a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link()
{
    let gate = Gate::open();
    let live = Live::reading("reads", &[("index.rs", Live::DOUBLED)], &gate);
    let outside = live.directory.join("aussen");
    let (mut run, mut swaps, mut refused) = (0, 0, 0);
    for (number, asked) in Reads::ASKED.into_iter().enumerate() {
        run += 1;
        Reads::prepared(&live, &outside, run);
        let (dry, checked) = Reads::served(&live, &gate, &outside, asked, None);
        eprintln!("{asked:?}: checked {checked:?}, answer {dry:?}");
        assert_eq!(dry.0, 200, "{asked:?} without a swap: {}", dry.1);
        assert!(
            ["alt", "innen", "\"bytes\":3"]
                .iter()
                .any(|inside| dry.1.contains(inside)),
            "{asked:?} without a swap: {}",
            dry.1
        );
        let announced = Reads::CHECKED[number];
        assert!(
            checked.len() == announced.len()
                && checked
                    .iter()
                    .zip(announced)
                    .all(|(path, expected)| path.ends_with(expected)),
            "{asked:?}: every read of the request is announced, {checked:?} against {announced:?}"
        );
        for at in 0..checked.len() {
            run += 1;
            Reads::prepared(&live, &outside, run);
            let before = Border::state(&outside, true);
            let (answer, seen) = Reads::served(&live, &gate, &outside, asked, Some(at));
            let after = Border::state(&outside, true);
            let moved = Border::state(&live.site("tor-weg"), false);
            let report = format!(
                "{asked:?}, swapped at read {at}:\nevents {seen:?}\noutside before {before:?}\noutside after {after:?}\nmoved folder {moved:?}\nanswer {answer:?}\nanswer without a swap {dry:?}"
            );
            eprintln!("{report}");
            assert!(
                seen.get(at)
                    .is_some_and(|event| event.ends_with(", then swapped")),
                "the swap happened at the read it was meant for\n{report}"
            );
            let leaked = answer.1.contains("draußen") || answer.1.contains("\"bytes\":8");
            eprintln!(
                "SUMMARY {asked:?} at {at}: {} outside, {} answer, {answer:?}",
                if after == before { "kept" } else { "LEAK" },
                match (leaked, answer == dry) {
                    (true, _) => "OUTSIDE",
                    (false, true) => "same",
                    (false, false) => "other",
                }
            );
            swaps += 1;
            assert_eq!(
                after, before,
                "nothing outside the served folder changes\n{report}"
            );
            assert!(
                !leaked,
                "nothing that lies outside the served folder is answered\n{report}"
            );
            let (status, body) = Reads::SWAPPED[number][at];
            assert!(
                answer.0 == status && (answer.1 == body || answer.1.contains(body)),
                "the answer after a swap at read {at} is {status} {body:?}\n{report}"
            );
            if answer != dry {
                refused += 1;
            }
        }
    }
    eprintln!("{swaps} swaps, {refused} refused, the others read where they were checked");
}

#[test]
fn a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder() {
    let gate = Gate::open();
    let page = "use std::fs;\n\npub fn run() -> String {\n    let moved = fs::rename(\"pub\", \"pub-weg\");\n    let linked = std::os::unix::fs::symlink(\"x/../..\", \"pub\");\n    let made = fs::create_dir(\"x\");\n    format!(\"{moved:?} {linked:?} {made:?}\")\n}\n";
    let files = [
        ("index.rs", Live::DOUBLED),
        ("umbau.rs", page),
        ("pub/geheim.txt", "innen"),
    ];
    let live = Live::reading("page-link", &files, &gate);
    fs::write(live.directory.join("geheim.txt"), "GEHEIM").expect("a file outside the site");
    for way in ["get", "api"] {
        let _ = fs::remove_file(live.site("pub"));
        for folder in ["pub", "pub-weg", "x"] {
            let _ = fs::remove_dir_all(live.site(folder));
        }
        fs::create_dir(live.site("pub")).expect("folder");
        fs::write(live.site("pub/geheim.txt"), "innen").expect("file");
        let beyond = |state: Vec<String>| -> Vec<String> {
            state
                .into_iter()
                .filter(|line| !line.starts_with("site/") && !line.starts_with("site "))
                .collect()
        };
        let before = beyond(Border::state(&live.directory, true));
        let (answer, changed, through) = thread::scope(|scope| {
            let reader = scope.spawn(|| match way {
                "get" => live.get("/pub/geheim.txt"),
                _ => live.api("get", r#"{"address":"/pub/geheim.txt"}"#),
            });
            let held = loop {
                let held = gate.any();
                if held.page == "read pub/geheim.txt" {
                    break held;
                }
                held.release();
            };
            let changing = scope.spawn(|| live.get("/umbau"));
            while !changing.is_finished() {
                if let Some(other) = gate.within(Duration::from_millis(10)) {
                    other.release();
                }
            }
            let changed = changing.join().expect("the page");
            let through = fs::read_to_string(live.site("pub/geheim.txt"));
            held.release();
            while !reader.is_finished() {
                if let Some(other) = gate.within(Duration::from_millis(10)) {
                    other.release();
                }
            }
            (reader.join().expect("the read"), changed, through)
        });
        let after = beyond(Border::state(&live.directory, true));
        let report = format!(
            "{way}: the page answered {} {:?}, the link leads to {through:?}, the read answered {} {:?}\noutside before {before:?}\noutside after {after:?}",
            changed.status, changed.body, answer.status, answer.body
        );
        eprintln!("{report}");
        assert_eq!(
            after, before,
            "nothing outside the served folder changes\n{report}"
        );
        assert_eq!(
            (changed.status, changed.header("x-rusterpret-error")),
            (501, "unsupported"),
            "a page makes no link with `..` in its target\n{report}"
        );
        assert!(
            changed
                .body
                .contains("a link to \"x/../..\" with `..` in its target"),
            "{report}"
        );
        assert!(
            fs::symlink_metadata(live.site("pub")).is_err(),
            "the page made no link\n{report}"
        );
        assert!(through.is_err(), "{report}");
        assert!(
            !answer.body.contains("GEHEIM"),
            "a read checked before the link was made does not follow it\n{report}"
        );
        match way {
            "get" => assert_eq!(answer.status, 404, "{report}"),
            _ => assert!(answer.body.contains("\"status\":404"), "{report}"),
        }
        assert_eq!(
            fs::read_to_string(live.site("pub-weg/geheim.txt"))
                .ok()
                .as_deref(),
            Some("innen"),
            "{report}"
        );
    }
}

#[test]
fn a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported() {
    let waiting = "use std::fs::File;\n\npub fn run() -> String {\n    let file = File::create(\"sperre\").unwrap();\n    file.lock().unwrap();\n    String::from(\"gesperrt\")\n}\n";
    let twice = "use std::fs::File;\n\npub fn run(way: &str) -> String {\n    let first = File::create(\"doppelt.txt\").unwrap();\n    let second = File::open(\"doppelt.txt\").unwrap();\n    if way == \"geteilt\" {\n        first.lock_shared().unwrap();\n        second.lock_shared().unwrap();\n        return String::from(\"beide geteilt\");\n    }\n    first.lock().unwrap();\n    if way == \"kopie\" {\n        let copy = first.try_clone().unwrap();\n        copy.lock().unwrap();\n        drop(first);\n        let again = copy.try_lock().is_ok();\n        return format!(\"kopie {again}\");\n    }\n    second.lock().unwrap();\n    String::from(\"nie\")\n}\n";
    let live = Live::folder_with(
        "lock-limit",
        &[
            ("index.rs", Live::DOUBLED),
            ("warten.rs", waiting),
            ("doppelt.rs", twice),
        ],
        &["--lock-limit", "1", "--port", "0"],
    );
    assert_eq!(live.get("/warten").body, "gesperrt");
    let held = fs::File::create(live.site("sperre")).expect("lock file");
    held.lock().expect("the test holds the lock");
    let started = Instant::now();
    let stopped = live.get("/warten");
    let waited = started.elapsed();
    assert_eq!(
        (stopped.status, stopped.header("x-rusterpret-error")),
        (500, "runtime"),
        "{}",
        stopped.body
    );
    assert!(
        stopped.body.contains("the program waited 1 second for a lock of the file \"sperre\", the longest a request waits for one (`--lock-limit`)"),
        "{}",
        stopped.body
    );
    assert!(
        waited >= Duration::from_secs(1) && waited < Duration::from_secs(10),
        "{waited:?}"
    );
    live.logged("/warten waits for a file lock");
    live.logged("/warten gave up waiting for a file lock after 1 second");
    thread::scope(|scope| {
        let answer = scope.spawn(|| live.get("/warten"));
        live.logged("/warten waits for a file lock");
        held.unlock().expect("the test releases the lock");
        let answer = answer.join().expect("the request");
        assert_eq!(
            (answer.status, answer.body.as_str()),
            (200, "gesperrt"),
            "a request that gets the lock before its limit goes on"
        );
    });
    assert_eq!(live.get("/warten").body, "gesperrt");
    let started = Instant::now();
    let itself = live.get("/doppelt?way=zweimal");
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(
        (itself.status, itself.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        itself.body
    );
    assert!(
        itself.body.contains("the program reached a lock of the file \"doppelt.txt\", which the program holds through another descriptor, so that it waits forever in a single thread"),
        "{}",
        itself.body
    );
    assert_eq!(live.get("/doppelt?way=geteilt").body, "beide geteilt");
    assert_eq!(live.get("/doppelt?way=kopie").body, "kopie true");
}

#[test]
fn a_page_reaches_no_hidden_file_while_the_interface_is_on() {
    let visible = Live::ABLAGE.replace("\".daten\"", "\"daten\"");
    let probing = "use std::fs;\n\npub fn run(path: &str, way: Option<&str>) -> String {\n    let told = match way {\n        Some(\"list\") => fs::read_dir(path).and_then(|entries| {\n            let mut names = entries.map(|entry| entry.map(|entry| entry.file_name())).collect::<Result<Vec<_>, _>>()?;\n            names.sort();\n            Ok(format!(\"sorted {names:?}\"))\n        }),\n        Some(\"real\") => fs::canonicalize(path).map(|real| real.display().to_string()),\n        Some(\"make\") => std::os::unix::fs::symlink(path, \"verweis\").map(|()| String::new()),\n        Some(\"move\") => fs::rename(path, \"verschoben\").map(|()| String::new()),\n        Some(_) => std::env::current_dir().map(|here| here.display().to_string()),\n        None => fs::read_to_string(path),\n    };\n    format!(\"{:?}\", told.map_err(|error| error.kind()))\n}\n";
    let live = Live::interface(
        "hidden",
        &[
            ("index.rs", Live::DOUBLED),
            ("vorgaenge.rs", Live::ABLAGE),
            ("sichtbar.rs", &visible),
            ("speicher.rs", Live::SPEICHER),
            ("lesen.rs", probing),
            (".env", "SECRET=1\n"),
            ("notiz.txt", "sichtbar\n"),
        ],
    );
    let hidden = |reply: &Reply, path: &str| {
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{path}: {}",
            reply.body
        );
        assert!(
            reply.body.contains(&format!(
                "the program reached the file {path:?}, which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches"
            )),
            "{}",
            reply.body
        );
    };
    hidden(&live.submit("/vorgaenge", "id=A-101"), ".daten");
    hidden(&live.get("/lesen?path=.env"), ".env");
    assert!(!live.site(".daten").exists());
    assert_eq!(
        live.get("/lesen?path=notiz.txt").body,
        "Ok(\"sichtbar\\n\")"
    );
    let through = live.api(
        "run",
        "{\"page\":\"/sichtbar\",\"form\":{\"id\":\"A-101\"}}",
    );
    let through = Parsed::parse(&through.body);
    assert_eq!(through.get("status"), &Parsed::Number(String::from("303")));
    assert_eq!(
        fs::read_to_string(live.site("daten/erledigt.txt")).expect("stored through the interface"),
        "A-101\n"
    );
    let listed = live.get("/sichtbar");
    assert!(
        listed
            .body
            .contains("<strong>A-101</strong> Angebot prüfen: erledigt</li>"),
        "{}",
        listed.body
    );
    hidden(&live.get("/lesen?path=.&way=list"), ".env");
    hidden(&live.get("/lesen?path=.env&way=real"), ".env");
    assert_eq!(live.get("/lesen?path=notiz.txt&way=make").body, "Ok(\"\")");
    assert_eq!(
        fs::read_link(live.site("verweis")).expect("the link the page made"),
        Path::new("notiz.txt")
    );
    assert_eq!(live.get("/lesen?path=verweis").body, "Ok(\"sichtbar\\n\")");
    hidden(&live.get("/lesen?path=.env&way=make"), ".env");
    std::os::unix::fs::symlink("notiz.txt", live.site("zeiger")).expect("a link the person made");
    assert_eq!(live.get("/lesen?path=zeiger&way=move").body, "Ok(\"\")");
    assert!(fs::symlink_metadata(live.site("zeiger")).is_err());
    assert_eq!(
        fs::read_link(live.site("verschoben")).expect("the link the page moved"),
        Path::new("notiz.txt")
    );
    assert_eq!(
        live.get("/lesen?path=verschoben").body,
        "Ok(\"sichtbar\\n\")"
    );
    fs::remove_file(live.site("verschoben")).expect("the moved link is removed");
    fs::write(live.site("umzug.txt"), "u").expect("a file to move");
    assert_eq!(live.get("/lesen?path=umzug.txt&way=move").body, "Ok(\"\")");
    assert!(live.site("verschoben").exists());
    let mut stored: Vec<_> = fs::read_dir(live.site("daten"))
        .expect("data folder")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    stored.sort();
    assert_eq!(
        live.get("/lesen?path=daten&way=list").body,
        format!("Ok({:?})", format!("sorted {stored:?}"))
    );
    let real = fs::canonicalize(live.site("")).expect("the site");
    assert_eq!(
        live.get("/lesen?path=notiz.txt&way=real").body,
        format!("Ok({:?})", real.join("notiz.txt").display().to_string())
    );
    assert_eq!(
        live.get("/lesen?path=.&way=here").body,
        format!("Ok({:?})", real.display().to_string())
    );
    let directory = Live::directory("hidden-single");
    let file = directory.join("live.rs");
    fs::write(&file, probing).expect("source file");
    fs::write(directory.join("notiz.txt"), "daneben\n").expect("file beside the page");
    let mut command = Live::server();
    command
        .arg("serve")
        .arg(&file)
        .args(["--port", "0", "--api"])
        .env("RUSTERPRET_TOKEN", Live::TOKEN);
    let single = Live::launch(command, directory, file);
    hidden(&single.get("/?path=notiz.txt"), "notiz.txt");
    hidden(&single.get("/?path=.&way=list"), ".");
    hidden(&single.get("/?path=live.rs&way=make"), "verweis");
    assert_eq!(
        single.get("/?path=live.rs").body,
        format!("Ok({probing:?})")
    );
}

#[test]
fn form_values_and_bodies_have_defined_limits() {
    let live = Live::interface(
        "form",
        &[
            ("index.rs", Live::DOUBLED),
            ("form.rs", Live::FORM),
            ("about.html", "<p>about</p>\n"),
            (
                "helper.rs",
                "fn post(x: i32) -> i32 {\n    x + 1\n}\n\npub fn run(x: i32) -> i32 {\n    post(x)\n}\n",
            ),
        ],
    );
    assert_eq!(live.get("/helper?x=4").body, "5");
    let helper = live.submit("/helper", "x=4");
    assert_eq!(
        (helper.status, helper.header("allow")),
        (405, "GET"),
        "a private `fn post` is a helper, not the entry point of a form: {}",
        helper.body
    );
    let native = |answer: form::Answer| (answer.status, answer.location, answer.body);
    Live::answers(
        &live.get("/form"),
        native(form::run(None)),
        "GET without name",
    );
    Live::answers(
        &live.get("/form?name=a+b%26c"),
        native(form::run(Some("a b&c"))),
        "GET with name",
    );
    let decoded = live.submit(
        "/form",
        "text=gr%C3%BC%C3%9F+dich%26%2B%3D&more=a%20b+c&count=3&sure=true",
    );
    Live::answers(
        &decoded,
        native(form::post("grüß dich&+=", Some("a b c"), 3, true)),
        "decoded",
    );
    Live::answers(
        &live.submit("/form", "sure=false&count=0&text="),
        native(form::post("", None, 0, false)),
        "422 without more",
    );
    for (count, expected) in [
        (
            7,
            "answered with the status 299, which this version does not send",
        ),
        (
            8,
            "answered with the location \"//elsewhere.example/\", which is not a path on this server",
        ),
        (9, "answered with the status 303 and no location"),
    ] {
        let wrong = live.submit("/form", &format!("text=x&count={count}&sure=true"));
        assert_eq!(
            (wrong.status, wrong.header("x-rusterpret-error")),
            (500, "runtime"),
            "{}",
            wrong.body
        );
        assert!(wrong.body.contains(expected), "{count}: {}", wrong.body);
    }
    for (body, expected) in [
        (
            "text=x&count=300&sure=true",
            "Form field count must be an integer in the u8 range (0 to 255).",
        ),
        (
            "text=x&count=1&sure=yes",
            "Form field sure must be `true` or `false`.",
        ),
        (
            "text=%FF&count=1&sure=true",
            "Form field text is not valid percent-encoded UTF-8.",
        ),
        (
            "text=%4&count=1&sure=true",
            "Form field text is not valid percent-encoded UTF-8.",
        ),
        (
            "count=1&sure=true",
            "Form field text is missing: `post` takes `text: &str`.",
        ),
    ] {
        let refused = live.submit("/form", body);
        assert_eq!(
            (refused.status, refused.body.as_str()),
            (400, expected),
            "{body}"
        );
    }
    let host = live.address.clone();
    let foreign = [
        vec![
            ("Host", host.as_str()),
            ("Origin", "http://elsewhere.example"),
        ],
        vec![("Host", host.as_str()), ("Origin", "null")],
        vec![("Host", host.as_str()), ("Sec-Fetch-Site", "cross-site")],
        vec![("Host", "elsewhere.example")],
        vec![],
    ];
    for headers in foreign {
        let mut headers = headers;
        headers.push(("Content-Type", Live::FORM_TYPE));
        let refused = live.post("/form", &headers, b"text=x&count=1&sure=true");
        assert_eq!(refused.status, 403, "{headers:?}: {}", refused.body);
    }
    let origin = format!("http://{host}");
    let own = live.post(
        "/form",
        &[
            ("Host", host.as_str()),
            ("Origin", origin.as_str()),
            ("Sec-Fetch-Site", "same-origin"),
            (
                "Content-Type",
                "application/x-www-form-urlencoded; charset=UTF-8",
            ),
        ],
        b"text=x&count=1&sure=true",
    );
    assert_eq!(own.status, 201, "{}", own.body);
    for media in [
        "application/json",
        "multipart/form-data; boundary=x",
        "text/plain",
    ] {
        let refused = live.post(
            "/form",
            &[("Host", host.as_str()), ("Content-Type", media)],
            b"text=x&count=1&sure=true",
        );
        assert_eq!(refused.status, 415, "{media}: {}", refused.body);
    }
    let unlabelled = live.post("/form", &[("Host", host.as_str())], b"text=x");
    assert_eq!(unlabelled.status, 415, "{}", unlabelled.body);
    let large = format!(
        "POST /form HTTP/1.1\r\nHost: {host}\r\nContent-Type: {}\r\nContent-Length: 65537\r\n\r\n",
        Live::FORM_TYPE
    );
    let refused = live.send(large.as_bytes());
    assert_eq!(refused.status, 413, "{}", refused.body);
    assert!(refused.body.contains("65536 bytes"), "{}", refused.body);
    let largest = format!("text={}&count=1&sure=true", "x".repeat(65536 - 23));
    assert_eq!(largest.len(), 65536);
    assert_eq!(live.submit("/form", &largest).status, 201);
    let short = format!(
        "POST /form HTTP/1.1\r\nHost: {host}\r\nContent-Type: {}\r\nContent-Length: 100\r\n\r\ntext=x",
        Live::FORM_TYPE
    );
    let incomplete = live.cut(short.as_bytes());
    assert_eq!(
        (incomplete.status, incomplete.body.as_str()),
        (400, "Incomplete HTTP request.")
    );
    let started = Instant::now();
    let stalled = live.send(short.as_bytes());
    assert_eq!(stalled.status, 408, "{}", stalled.body);
    assert!(started.elapsed() < Duration::from_secs(30));
    let chunked = format!(
        "POST /form HTTP/1.1\r\nHost: {host}\r\nContent-Type: {}\r\nTransfer-Encoding: chunked\r\n\r\n6\r\ntext=x\r\n0\r\n\r\n",
        Live::FORM_TYPE
    );
    assert_eq!(live.send(chunked.as_bytes()).status, 400);
    let without = live.submit("/", "x=3");
    assert_eq!(
        (without.status, without.header("allow")),
        (405, "GET"),
        "{}",
        without.body
    );
    assert_eq!(
        without.body,
        "This page takes no form: it has no `pub fn post`."
    );
    let file = live.submit("/about.html", "x=3");
    assert_eq!((file.status, file.header("allow")), (405, "GET"));
    let put = live.send(
        format!("PUT /form HTTP/1.1\r\nHost: {host}\r\nContent-Length: 0\r\n\r\n").as_bytes(),
    );
    assert_eq!((put.status, put.header("allow")), (405, "GET, POST"));
    assert_eq!(live.submit("/nothing", "x=3").status, 404);
    assert_eq!(live.get("/?x=21").body, doubled::run(21).to_string());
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
            "/?name=a&count=-0&loud=true&shift=1",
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
    let signed = live.get("/?name=a&count=%2B2&loud=false&shift=-0");
    assert_eq!(
        (signed.status, signed.body.as_str()),
        (
            200,
            format!("aa {}", "-0".parse::<i64>().expect("Rust reads -0") - 1).as_str()
        )
    );
    assert!("-0".parse::<u8>().is_err() && "+2".parse::<u8>() == Ok(2));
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
    let foreign =
        live.send(b"POST /run?x=7 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n");
    assert_eq!(foreign.status, 403, "{}", foreign.body);
    let post = live.send(
        format!(
            "POST /run?x=7 HTTP/1.1\r\nHost: {}\r\nContent-Length: 0\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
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
fn request_after_a_module_change_never_gets_the_older_module() {
    let gate = Gate::open();
    let live = Live::gated(
        "joined",
        &[
            (
                "a.rs",
                "mod shared;\n\npub fn run() -> i32 {\n    shared::value()\n}\n",
            ),
            ("shared.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        &gate,
    );
    thread::scope(|scope| {
        let first = scope.spawn(|| live.get("/a"));
        let held = gate.next("a.rs");
        fs::write(
            live.site("shared.rs"),
            "pub fn value() -> i32 {\n    2\n}\n",
        )
        .expect("edit");
        let later: Vec<_> = (0..3).map(|_| scope.spawn(|| live.get("/a"))).collect();
        for _ in 0..3 {
            live.logged("a.rs waits for the preparation of version 1");
        }
        held.release();
        for _ in 0..2 {
            live.logged("a.rs waits for the preparation of version 2");
        }
        gate.next("a.rs").release();
        let first = first.join().expect("request");
        assert_eq!(Live::state(&first), (200, "1", "1", "fresh"));
        let mut kinds: Vec<String> = later
            .into_iter()
            .map(|reply| {
                let reply = reply.join().expect("request");
                let (status, body, version, kind) = Live::state(&reply);
                assert_eq!((status, body, version), (200, "2", "2"), "{}", reply.body);
                kind.to_owned()
            })
            .collect();
        kinds.sort();
        assert_eq!(kinds, ["fresh", "shared", "shared"]);
    });
    assert_eq!(Live::state(&live.get("/a")), (200, "2", "2", "reused"));
}

#[test]
fn a_reused_page_checks_its_own_files_and_no_source_of_the_library() {
    let page = "mod helfer;\n\nuse std::sync::atomic::{AtomicUsize, Ordering};\n\npub fn run(x: i32) -> String {\n    let number = AtomicUsize::new(helfer::start());\n    let order = std::hint::black_box([Ordering::Relaxed, Ordering::SeqCst][x as usize % 2]);\n    format!(\"{}\", Some(number.load(order)).unwrap())\n}\n";
    let gate = Gate::open();
    let live = Live::gated(
        "own-sources",
        &[
            ("index.rs", page),
            ("helfer.rs", "pub fn start() -> usize {\n    7\n}\n"),
        ],
        &gate,
    );
    let first = live.through(&gate, "/?x=0", "index.rs");
    assert_eq!(Live::state(&first), (200, "7", "1", "fresh"));
    let (reply, outside) = thread::scope(|scope| {
        let reply = scope.spawn(|| live.get("/?x=1"));
        let mut outside = Vec::new();
        while !reply.is_finished() {
            if let Some(held) = gate.within(Duration::from_millis(10)) {
                outside.push(held.page.clone());
                held.release();
            }
        }
        (reply.join().expect("request"), outside)
    });
    assert_eq!(Live::state(&reply), (200, "7", "1", "reused"));
    assert_eq!(
        outside,
        Vec::<String>::new(),
        "a reused page checks the files it was compiled from, and the sources of the toolchain are none of them"
    );
    fs::write(
        live.site("helfer.rs"),
        "pub fn start() -> usize {\n    8\n}\n",
    )
    .expect("edit");
    let changed = live.through(&gate, "/?x=0", "index.rs");
    assert_eq!(Live::state(&changed), (200, "8", "2", "fresh"));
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
                .contains("a.rs was not prepared within the limit of 3 s"),
            "{}",
            first.body
        );
        assert!(
            first.body.contains("ms to the analysis, which was stopped"),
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
        let replies: Vec<_> = (0..4)
            .map(|number| {
                let live = &live;
                scope.spawn(move || live.get(&format!("/p{number}")))
            })
            .collect();
        let held: Vec<Held> = (0..4).map(|_| gate.any()).collect();
        let stuck = live.analysers();
        assert_eq!(stuck.len(), 4, "{stuck:?}");
        let late = live.get("/p4");
        for reply in replies
            .into_iter()
            .map(|reply| reply.join().expect("request"))
        {
            assert_eq!(reply.status, 503, "{}", reply.body);
            assert_eq!(reply.header("x-rusterpret-error"), "compiler");
            assert!(
                reply
                    .body
                    .contains("was not prepared within the limit of 3 s"),
                "{}",
                reply.body
            );
        }
        assert_eq!(late.status, 503, "{}", late.body);
        assert_eq!(late.header("x-rusterpret-error"), "compiler");
        assert!(late.body.contains("the limit of 3 s"), "{}", late.body);
        let waited = late
            .body
            .split(" ms went to waiting")
            .next()
            .and_then(|before| before.rsplit(' ').next())
            .and_then(|number| number.parse::<u64>().ok());
        assert!(
            late.body.contains("no analysis process became free")
                || waited.is_some_and(|waited| waited >= 1_000),
            "{}",
            late.body
        );
        let waited = started.elapsed();
        assert!(
            (Duration::from_secs(3)..Duration::from_secs(8)).contains(&waited),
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
fn the_version_is_told_by_both_flags_and_another_flag_gives_the_usage() {
    for flag in ["--version", "-V"] {
        let output = Live::server().arg(flag).output().expect("rusterpret runs");
        assert!(output.status.success(), "{flag}: {output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("rusterpret {}\n", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
    }
    let output = Live::server()
        .arg("--versions")
        .output()
        .expect("rusterpret runs");
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("\n       rusterpret --version | -V"),
        "{output:?}"
    );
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
        &["serve", "x.rs", "--lock-limit"],
        &["serve", "x.rs", "--lock-limit", "0"],
        &["serve", "x.rs", "--lock-limit", "3601"],
        &["serve", "x.rs", "--port", "0", "--speed", "9"],
        &["serve", "x.rs", "--api", "yes"],
        &["mcp", "x.rs", "--port"],
        &["mcp", "x.rs", "--api"],
        &["mcp", "a", "b"],
        &["serve", "x.rs", "--host", "example.test"],
        &["serve", "x.rs", "--api", "--host"],
        &["serve", "x.rs", "--api", "--host", ""],
        &["serve", "x.rs", "--api", "--host", "two words"],
        &["mcp", "x.rs", "--host", "example.test"],
        &["playground", "folder"],
        &["playground", "--port"],
        &["playground", "--sessions", "0"],
        &["playground", "--idle", "0"],
        &["playground", "--lifetime", "0"],
        &["playground", "--call-limit", "soon"],
        &["playground", "--host", ""],
        &["playground", "--one-address", "--preview-port", "1"],
        &["playground", "--machine", "firecracker"],
        &[
            "playground",
            "--machine",
            "a",
            "--kernel",
            "b",
            "--image",
            "c",
            "--memory",
            "64",
        ],
        &[
            "playground",
            "--machine",
            "a",
            "--kernel",
            "b",
            "--image",
            "c",
            "--processors",
            "0",
        ],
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
    Live::put(&live.site("calc"), b"data of the page\n");
    let program = live.get("/calc?x=1");
    assert_eq!(
        (
            program.status,
            program.header("x-rusterpret-hidden"),
            program.body == "data of the page\n"
        ),
        (200, "calc", false),
        "a file without an extension does not take the address of the program of the same name: {}",
        program.body
    );
    live.logged("note: calc.rs takes precedence over calc");
    fs::remove_file(live.site("calc")).expect("the file without an extension");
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

struct Wire;

impl Wire {
    const META: &'static str = "\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2026-07-28\",\"io.modelcontextprotocol/clientCapabilities\":{}}";
    const VERSION: (&'static str, &'static str) = ("MCP-Protocol-Version", "2026-07-28");
    const NAMES: [&'static str; 11] = [
        "about", "pages", "describe", "run", "get", "evaluate", "read", "write", "move", "remove",
        "log",
    ];

    fn quoted(text: &str) -> String {
        let mut out = String::from("\"");
        for character in text.chars() {
            match character {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                control if (control as u32) < 0x20 => {
                    out.push_str(&format!("\\u{:04x}", control as u32));
                }
                other => out.push(other),
            }
        }
        out.push('"');
        out
    }

    fn text(json: &str, name: &str) -> String {
        let mark = format!("\"{name}\":\"");
        let start = json
            .find(&mark)
            .unwrap_or_else(|| panic!("no text member `{name}` in {json}"))
            + mark.len();
        let mut out = String::new();
        let mut rest = json[start..].chars();
        while let Some(character) = rest.next() {
            match character {
                '"' => return out,
                '\\' => match rest.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('u') => {
                        let digits: String = rest.by_ref().take(4).collect();
                        let code = u32::from_str_radix(&digits, 16).expect("four hex digits");
                        out.push(char::from_u32(code).expect("a character"));
                    }
                    Some(other) => out.push(other),
                    None => break,
                },
                other => out.push(other),
            }
        }
        panic!("unfinished text member `{name}` in {json}")
    }

    fn returned(reply: &str) -> String {
        match reply.split_once("\"structuredContent\":") {
            Some((_, rest)) => rest
                .rsplit_once(",\"isError\":")
                .unwrap_or_else(|| panic!("no isError in {reply}"))
                .0
                .to_owned(),
            None => Self::text(reply, "text"),
        }
    }

    fn call(id: u32, tool: &str, arguments: &str, meta: bool) -> String {
        let meta = if meta {
            format!(",{}", Self::META)
        } else {
            String::new()
        };
        format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"tools/call\",\"params\":{{\"name\":\"{tool}\",\"arguments\":{arguments}{meta}}}}}"
        )
    }

    fn steady(text: &str) -> String {
        let mut parts = text.split("thread 'main' (");
        let mut steady = parts.next().unwrap_or("").to_owned();
        for part in parts {
            steady.push_str("thread 'main' (");
            steady.push_str(part.trim_start_matches(|digit: char| digit.is_ascii_digit()));
        }
        steady
    }

    fn names(listing: &str) -> Vec<String> {
        listing
            .split("{\"name\":\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .map(str::to_owned)
            .collect()
    }
}

struct Pipe {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    site: PathBuf,
    errors: Said,
}

impl Pipe {
    fn open(name: &str, files: &[(&str, &str)]) -> Pipe {
        Self::started(name, files, "", &[])
    }

    fn started(name: &str, files: &[(&str, &str)], target: &str, options: &[&str]) -> Pipe {
        Self::launched(name, files, target, options, None)
    }

    fn behind(name: &str, files: &[(&str, &str)], gate: &Gate) -> Pipe {
        Self::launched(name, files, "", &[], Some(gate))
    }

    fn launched(
        name: &str,
        files: &[(&str, &str)],
        target: &str,
        options: &[&str],
        gate: Option<&Gate>,
    ) -> Pipe {
        let site = Live::directory(name).join("site");
        for (path, content) in files {
            Live::put(&site.join(path), content.as_bytes());
        }
        let mut command = Live::server();
        if let Some(gate) = gate {
            command.env("RUSTERPRET_GATE", &gate.address);
        }
        command.arg("mcp").arg(site.join(target)).args(options);
        Self::piped(command, site)
    }

    fn argued(name: &str, inside: bool, arguments: impl FnOnce(&Path) -> Vec<String>) -> Pipe {
        let site = Live::directory(name).join("site");
        fs::create_dir_all(&site).expect("the folder of the site");
        let mut command = Live::server();
        command.args(arguments(&site));
        if inside {
            command.current_dir(&site);
        }
        Self::piped(command, site)
    }

    fn piped(mut command: Command, site: PathBuf) -> Pipe {
        let mut child = command
            .env("RUSTERPRET_CACHE", Live::CACHE)
            .env("RUSTERPRET_TOKEN", Live::TOKEN)
            .env("RUSTERPRET_PROBE", "visible")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("rusterpret must start");
        let errors = Said::of(child.stderr.take().expect("piped stderr"));
        let output = BufReader::new(child.stdout.take().expect("piped stdout"));
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                let _ = sender.send(line);
            }
        });
        Pipe {
            input: child.stdin.take(),
            child,
            lines,
            site,
            errors,
        }
    }

    fn tell(&mut self, line: &str) {
        let input = self.input.as_mut().expect("open input");
        input.write_all(line.as_bytes()).expect("write");
        input.write_all(b"\n").expect("write");
        input.flush().expect("flush");
    }

    fn ask(&mut self, line: &str) -> String {
        self.tell(line);
        let reply = self
            .lines
            .recv_timeout(Duration::from_secs(60))
            .unwrap_or_else(|_| {
                panic!(
                    "no answer to {line}\nthe standard error of the server:\n{}",
                    self.errors.shown()
                )
            });
        assert!(
            reply
                .trim_start_matches('[')
                .starts_with("{\"jsonrpc\":\"2.0\","),
            "not an MCP message: {reply}"
        );
        reply
    }

    fn ended(&mut self) -> bool {
        drop(self.input.take());
        let patience = Instant::now() + Duration::from_secs(20);
        while Instant::now() < patience {
            if let Ok(Some(status)) = self.child.try_wait() {
                return status.success();
            }
            thread::sleep(Duration::from_millis(20));
        }
        false
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Parsed {
    Null,
    Flag(bool),
    Number(String),
    Text(String),
    List(Vec<Parsed>),
    Object(Vec<(String, Parsed)>),
}

impl Parsed {
    fn parse(text: &str) -> Parsed {
        let mut rest = text.chars().peekable();
        let tree = Self::value(&mut rest);
        assert!(rest.next().is_none(), "text after the JSON value: {text}");
        tree
    }

    fn file(path: &str) -> Parsed {
        let mut packed = String::new();
        let (mut quoted, mut escaped) = (false, false);
        for character in Document::read(path).0.chars() {
            match (quoted, escaped, character) {
                (true, true, _) => escaped = false,
                (true, false, '\\') => escaped = true,
                (true, false, '"') => quoted = false,
                (true, false, _) => {}
                (false, _, space) if space.is_ascii_whitespace() => continue,
                (false, _, other) => quoted = other == '"',
            }
            packed.push(character);
        }
        Self::parse(&packed)
    }

    fn value(rest: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Parsed {
        match rest.next().expect("a JSON value") {
            'n' => Self::word(rest, "ull", Parsed::Null),
            't' => Self::word(rest, "rue", Parsed::Flag(true)),
            'f' => Self::word(rest, "alse", Parsed::Flag(false)),
            '"' => Parsed::Text(Self::string(rest)),
            '[' => {
                let mut items = Vec::new();
                if rest.next_if_eq(&']').is_some() {
                    return Parsed::List(items);
                }
                loop {
                    items.push(Self::value(rest));
                    match rest.next() {
                        Some(',') => {}
                        Some(']') => return Parsed::List(items),
                        other => panic!("{other:?} in a list"),
                    }
                }
            }
            '{' => {
                let mut members: Vec<(String, Parsed)> = Vec::new();
                if rest.next_if_eq(&'}').is_some() {
                    return Parsed::Object(members);
                }
                loop {
                    assert_eq!(rest.next(), Some('"'), "a member name");
                    let name = Self::string(rest);
                    assert_eq!(rest.next(), Some(':'), "a colon after {name}");
                    assert!(
                        !members.iter().any(|(known, _)| *known == name),
                        "the member {name} twice"
                    );
                    members.push((name, Self::value(rest)));
                    match rest.next() {
                        Some(',') => {}
                        Some('}') => return Parsed::Object(members),
                        other => panic!("{other:?} in an object"),
                    }
                }
            }
            first => {
                let mut number = String::from(first);
                while let Some(next) =
                    rest.next_if(|next| next.is_ascii_digit() || ".eE+-".contains(*next))
                {
                    number.push(next);
                }
                assert!(number.parse::<f64>().is_ok(), "not a number: {number}");
                Parsed::Number(number)
            }
        }
    }

    fn word(
        rest: &mut std::iter::Peekable<std::str::Chars<'_>>,
        expected: &str,
        tree: Parsed,
    ) -> Parsed {
        let found: String = rest.by_ref().take(expected.len()).collect();
        assert_eq!(found, expected, "an unknown JSON word");
        tree
    }

    fn unit(rest: &mut std::iter::Peekable<std::str::Chars<'_>>) -> u32 {
        let digits: String = rest.by_ref().take(4).collect();
        u32::from_str_radix(&digits, 16).expect("four hex digits")
    }

    fn string(rest: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
        let mut out = String::new();
        loop {
            match rest.next().expect("an unfinished string") {
                '"' => return out,
                '\\' => match rest.next().expect("an escape") {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let high = Self::unit(rest);
                        let code = if (0xD800..0xDC00).contains(&high) {
                            assert_eq!((rest.next(), rest.next()), (Some('\\'), Some('u')));
                            0x10000 + ((high - 0xD800) << 10) + (Self::unit(rest) - 0xDC00)
                        } else {
                            high
                        };
                        out.push(char::from_u32(code).expect("a character"));
                    }
                    other => out.push(other),
                },
                other => out.push(other),
            }
        }
    }

    fn find(&self, name: &str) -> Option<&Parsed> {
        match self {
            Parsed::Object(members) => members
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn get(&self, name: &str) -> &Parsed {
        self.find(name)
            .unwrap_or_else(|| panic!("no member `{name}` in {self:?}"))
    }

    fn text(&self) -> &str {
        match self {
            Parsed::Text(text) => text,
            other => panic!("not a string: {other:?}"),
        }
    }

    fn items(&self) -> &[Parsed] {
        match self {
            Parsed::List(items) => items,
            other => panic!("not a list: {other:?}"),
        }
    }

    fn names(&self) -> Vec<&str> {
        match self {
            Parsed::Object(members) => members.iter().map(|(name, _)| name.as_str()).collect(),
            other => panic!("not an object: {other:?}"),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Parsed::Null => "null",
            Parsed::Flag(_) => "boolean",
            Parsed::Number(number) if number.contains(['.', 'e', 'E']) => "number",
            Parsed::Number(_) => "integer",
            Parsed::Text(_) => "string",
            Parsed::List(_) => "array",
            Parsed::Object(_) => "object",
        }
    }

    fn is(&self, kind: &str) -> bool {
        self.kind() == kind || (kind == "number" && self.kind() == "integer")
    }

    fn faults(&self, schema: &Parsed, place: &str) -> Vec<String> {
        let Parsed::Object(rules) = schema else {
            panic!("the schema at {place} is not an object");
        };
        let properties = match schema.find("properties") {
            Some(Parsed::Object(properties)) => properties.as_slice(),
            _ => &[],
        };
        let described = |name: &str| {
            properties
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, schema)| schema)
        };
        let mut faults = Vec::new();
        for (rule, expected) in rules {
            match (rule.as_str(), expected, self) {
                ("description" | "title", Parsed::Text(_), _) => {}
                ("type", Parsed::Text(kind), _) => {
                    if !self.is(kind) {
                        faults.push(format!("{place} is {} and not {kind}", self.kind()));
                    }
                }
                ("type", Parsed::List(kinds), _) => {
                    if !kinds.iter().any(|kind| self.is(kind.text())) {
                        faults.push(format!("{place} is {} and none of {kinds:?}", self.kind()));
                    }
                }
                ("enum", Parsed::List(values), _) => {
                    if !values.contains(self) {
                        faults.push(format!("{place} is {self:?} and none of {values:?}"));
                    }
                }
                ("required", Parsed::List(names), Parsed::Object(_)) => {
                    for name in names.iter().map(Parsed::text) {
                        if self.find(name).is_none() {
                            faults.push(format!("{place} lacks {name}"));
                        }
                    }
                }
                ("properties", Parsed::Object(_), Parsed::Object(members)) => {
                    for (name, value) in members {
                        if let Some(schema) = described(name) {
                            faults.extend(value.faults(schema, &format!("{place}.{name}")));
                        }
                    }
                }
                ("additionalProperties", rule, Parsed::Object(members)) => {
                    for (name, value) in
                        members.iter().filter(|(name, _)| described(name).is_none())
                    {
                        match rule {
                            Parsed::Flag(false) => {
                                faults.push(format!("{place} has the unknown member {name}"));
                            }
                            Parsed::Flag(true) => {}
                            schema => {
                                faults.extend(value.faults(schema, &format!("{place}.{name}")));
                            }
                        }
                    }
                }
                ("items", schema, Parsed::List(items)) => {
                    for (index, item) in items.iter().enumerate() {
                        faults.extend(item.faults(schema, &format!("{place}[{index}]")));
                    }
                }
                ("required" | "properties" | "additionalProperties" | "items", _, _) => {}
                _ => panic!("the test does not know the schema keyword `{rule}` at {place}"),
            }
        }
        faults
    }
}

#[test]
fn api_runs_reads_and_writes_what_a_browser_and_an_editor_do() {
    let live = Live::interface(
        "api",
        &[
            ("index.rs", Live::DOUBLED),
            ("text.rs", Live::COLLECTIONS),
            ("about.html", "<p>about</p>\n"),
        ],
    );
    fs::write(live.site("blob.bin"), [0xFFu8, 0x00, 0x10]).expect("binary file");
    let index = live.get("/.rusterpret/api");
    assert_eq!(
        index.status, 401,
        "without the token the prefix must stay closed"
    );
    let token = format!("Bearer {}", Live::TOKEN);
    let index = live.send(
        format!(
            "GET /.rusterpret/api HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(index.status, 200, "{}", index.body);
    assert_eq!(index.header("content-type"), "application/json");
    let operations = index
        .body
        .split_once("\"operations\":")
        .map_or("", |(_, rest)| rest);
    assert_eq!(Wire::names(operations), Wire::NAMES);
    for x in [0, 7, -3, 1_073_741_823, 1_073_741_824, 2_000_000_000] {
        let reply = live.api(
            "run",
            &format!("{{\"page\":\"/\",\"arguments\":{{\"x\":{x}}}}}"),
        );
        assert_eq!(reply.status, 200, "{}", reply.body);
        match Live::native(|| doubled::run(x).to_string()) {
            Ok(expected) => {
                assert!(reply.body.starts_with("{\"status\":200,"), "{}", reply.body);
                assert_eq!(Wire::text(&reply.body, "body"), expected, "x={x}");
            }
            Err(message) => {
                assert!(reply.body.starts_with("{\"status\":500,"), "{}", reply.body);
                assert_eq!(Wire::text(&reply.body, "X-Rusterpret-Error"), "runtime");
                let body = Wire::text(&reply.body, "body");
                assert!(body.ends_with(&format!(":\n{message}")), "x={x}: {body}");
            }
        }
    }
    for x in [39, -7, 12] {
        let reply = live.api(
            "run",
            &format!("{{\"page\":\"/text\",\"arguments\":{{\"x\":{x}}}}}"),
        );
        assert_eq!(
            Wire::text(&reply.body, "body"),
            collections::run(x),
            "x={x}"
        );
        let asked = live.api(
            "evaluate",
            &format!(
                "{{\"source\":{},\"arguments\":{{\"x\":\"{x}\"}}}}",
                Wire::quoted(Live::COLLECTIONS)
            ),
        );
        assert_eq!(
            Wire::text(&asked.body, "body"),
            collections::run(x),
            "x={x}"
        );
    }
    let printing = "pub fn run(n: u8) -> u8 {\n    println!(\"seen {n}\");\n    n + 1\n}\n";
    let printed = live.api(
        "evaluate",
        &format!(
            "{{\"source\":{},\"arguments\":{{\"n\":3}}}}",
            Wire::quoted(printing)
        ),
    );
    assert_eq!(
        (
            Wire::text(&printed.body, "body"),
            Wire::text(&printed.body, "printed")
        ),
        (String::from("4"), String::from("seen 3\n")),
        "{}",
        printed.body
    );
    let log = live.api("log", "{}");
    assert!(log.body.contains("\"text\":\"seen 3\""), "{}", log.body);
    let last = log
        .body
        .split_once("\"last\":")
        .and_then(|(_, rest)| rest.split(',').next())
        .expect("last line number")
        .to_owned();
    let later = live.api("log", &format!("{{\"after\":{last}}}"));
    let next = last.parse::<u64>().expect("a line number") + 1;
    assert_eq!(
        later.body,
        format!(
            "{{\"last\":{next},\"lines\":[{{\"number\":{next},\"text\":\"POST /.rusterpret/api/log -> 200 OK\"}}]}}"
        )
    );
    let loud =
        "pub fn run(n: usize) -> usize {\n    println!(\"{}\", \"y\".repeat(n));\n    n\n}\n";
    for (n, kept) in [(3_000usize, 3_001usize), (1_500_000, 1_048_576)] {
        let reply = live.api(
            "evaluate",
            &format!(
                "{{\"source\":{},\"arguments\":{{\"n\":{n}}}}}",
                Wire::quoted(loud)
            ),
        );
        let answer = Parsed::parse(&reply.body);
        assert_eq!(answer.get("body").text(), n.to_string());
        assert_eq!(answer.get("printed").text().len(), kept, "n={n}");
        assert_eq!(
            answer.get("printed_bytes"),
            &Parsed::Number((n + 1).to_string()),
            "n={n}"
        );
    }
    let kept = Parsed::parse(&live.api("log", "{\"limit\":1000}").body);
    let long: Vec<&str> = kept
        .get("lines")
        .items()
        .iter()
        .map(|line| line.get("text").text())
        .filter(|text| text.starts_with("yyy"))
        .collect();
    assert_eq!(
        long,
        [
            format!("{} ... (3000 bytes)", "y".repeat(1_024)),
            format!("{} ... (1500000 bytes)", "y".repeat(1_024)),
        ]
    );
    let many = "pub fn run(n: u32, width: usize) -> u32 {\n    for line in 0..n {\n        println!(\"{} {line}\", \"z\".repeat(width));\n    }\n    n\n}\n";
    let fill = |n: u32, width: usize| {
        let reply = live.api(
            "evaluate",
            &format!(
                "{{\"source\":{},\"arguments\":{{\"n\":{n},\"width\":{width}}}}}",
                Wire::quoted(many)
            ),
        );
        assert_eq!(Wire::text(&reply.body, "body"), n.to_string());
        Parsed::parse(&live.api("log", "{\"after\":0,\"limit\":1000}").body)
    };
    let number = |value: &Parsed| match value {
        Parsed::Number(number) => number.parse::<u64>().expect("a line number"),
        other => panic!("not a number: {other:?}"),
    };
    let short = fill(2_100, 3);
    let oldest = &short.get("lines").items()[0];
    assert_eq!(
        number(short.get("last")) - number(oldest.get("number")),
        1_999,
        "the server keeps its last 2,000 lines"
    );
    let long = fill(600, 1_000);
    let kept = Parsed::parse(&live.api("log", "{\"limit\":1000}").body);
    let wide: Vec<&str> = kept
        .get("lines")
        .items()
        .iter()
        .map(|line| line.get("text").text())
        .filter(|text| text.len() > 1_000)
        .collect();
    assert!(
        (500..=524).contains(&wide.len()),
        "512 KiB of text are kept, and {} lines of 1,000 bytes were",
        wide.len()
    );
    assert_eq!(
        wide.last().copied(),
        Some(format!("{} 599", "z".repeat(1_000)).as_str())
    );
    assert!(number(long.get("last")) > number(short.get("last")) + 600);
    let heavy = live.api(
        "write",
        &format!(
            "{{\"file\":\"heavy.txt\",\"content\":\"{}\"}}",
            "x".repeat(1_048_577)
        ),
    );
    assert_eq!(
        heavy.status,
        400,
        "{}",
        &heavy.body[..heavy.body.len().min(300)]
    );
    assert_eq!(
        Wire::text(&heavy.body, "message"),
        "the content has 1048577 bytes, and `write` takes at most 1048576"
    );
    assert!(!live.site("heavy.txt").exists());
    let described = live.api("describe", "{\"page\":\"/\"}");
    for expected in [
        "\"kind\":\"program\",\"file\":\"index.rs\"",
        "\"state\":\"ready\"",
        "\"parameters\":[{\"name\":\"x\",\"type\":\"i32\",\"example\":\"7\"}]",
        "\"returns\":\"integer\"",
    ] {
        assert!(
            described.body.contains(expected),
            "{expected} in {}",
            described.body
        );
    }
    let broken = "pub fn run(x: i32) -> i32 {\n    \"text\"\n}\n";
    let written = live.api(
        "write",
        &format!(
            "{{\"file\":\"new/page.rs\",\"content\":{}}}",
            Wire::quoted(broken)
        ),
    );
    assert_eq!(
        written.body,
        format!(
            "{{\"file\":\"new/page.rs\",\"bytes\":{},\"created\":true}}",
            broken.len()
        )
    );
    assert_eq!(
        fs::read_to_string(live.site("new/page.rs")).expect("written file"),
        broken
    );
    let described = live.api("describe", "{\"page\":\"/new/page\"}");
    assert!(
        described.body.contains("\"state\":\"diagnostic\""),
        "{}",
        described.body
    );
    assert!(Wire::text(&described.body, "report").contains("error[E0308]"));
    let repaired = "pub fn run(x: i32) -> i32 {\n    x - 1\n}\n";
    let written = live.api(
        "write",
        &format!(
            "{{\"file\":\"new/page.rs\",\"content\":{}}}",
            Wire::quoted(repaired)
        ),
    );
    assert!(
        written.body.ends_with("\"created\":false}"),
        "{}",
        written.body
    );
    let reply = live.api("run", "{\"page\":\"/new/page\",\"arguments\":{\"x\":10}}");
    assert_eq!(Wire::text(&reply.body, "body"), "9");
    assert_eq!(live.get("/new/page?x=10").body, "9");
    let read = live.api("read", "{\"file\":\"new/page.rs\"}");
    assert_eq!(Wire::text(&read.body, "content"), repaired);
    assert_eq!(
        live.api("pages", "{}").body,
        "{\"pages\":[{\"file\":\"about.html\",\"address\":\"/about\",\"kind\":\"file\"},{\"file\":\"blob.bin\",\"address\":\"/blob.bin\",\"kind\":\"file\"},{\"file\":\"index.rs\",\"address\":\"/\",\"kind\":\"program\"},{\"file\":\"new/page.rs\",\"address\":\"/new/page\",\"kind\":\"program\"},{\"file\":\"text.rs\",\"address\":\"/text\",\"kind\":\"program\"}],\"truncated\":false}"
    );
    assert_eq!(
        live.api("remove", "{\"file\":\"new/page.rs\"}").body,
        "{\"file\":\"new/page.rs\",\"removed\":true}"
    );
    assert!(!live.site("new/page.rs").exists());
    let gone = live.api("run", "{\"page\":\"/new/page\"}");
    assert!(gone.body.starts_with("{\"status\":404,"), "{}", gone.body);
    assert_eq!(live.api("remove", "{\"file\":\"new/page.rs\"}").status, 404);
    let blob = live.api("get", "{\"address\":\"/blob.bin\"}");
    assert!(
        blob.body
            .contains("\"body\":\"/wAQ\",\"encoding\":\"base64\",\"bytes\":3"),
        "{}",
        blob.body
    );
    let read = live.api("read", "{\"file\":\"blob.bin\"}");
    assert_eq!(Wire::text(&read.body, "encoding"), "base64");
    let copied = live.api(
        "write",
        &format!(
            "{{\"file\":\"copy.bin\",\"content\":{},\"encoding\":\"base64\"}}",
            Wire::quoted(&Wire::text(&read.body, "content"))
        ),
    );
    assert_eq!(
        (copied.status, copied.body.as_str()),
        (200, "{\"file\":\"copy.bin\",\"bytes\":3,\"created\":true}")
    );
    assert_eq!(
        fs::read(live.site("copy.bin")).expect("copy"),
        fs::read(live.site("blob.bin")).expect("blob")
    );
    assert_eq!(live.api("remove", "{\"file\":\"copy.bin\"}").status, 200);
    for (arguments, expected) in [
        (
            "{\"file\":\"copy.bin\",\"content\":\"not base64!\",\"encoding\":\"base64\"}",
            "the argument `content` is not valid base64",
        ),
        (
            "{\"file\":\"copy.bin\",\"content\":\"x\",\"encoding\":\"hex\"}",
            "the argument `encoding` must be utf-8 or base64",
        ),
    ] {
        let refused = live.api("write", arguments);
        assert_eq!(refused.status, 400, "{arguments}");
        assert_eq!(Wire::text(&refused.body, "message"), expected);
    }
    assert!(!live.site("copy.bin").exists());
    let about = live.api("get", "{\"address\":\"/about\"}");
    assert_eq!(Wire::text(&about.body, "body"), "<p>about</p>\n");
    assert_eq!(Wire::text(&about.body, "content_type"), Live::HTML);
    let by_query = live.send(
        format!(
            "GET /.rusterpret/api/run?page=/&arguments=%7B%22x%22%3A4%7D HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(Wire::text(&by_query.body, "body"), "8");
    for (operation, arguments, status, expected) in [
        (
            "run",
            "{\"page\":\"/\",\"extra\":1}",
            400,
            "`run` takes no argument `extra`",
        ),
        ("run", "{}", 400, "the argument `page` is missing"),
        (
            "run",
            "{\"page\":7}",
            400,
            "the argument `page` must be a string",
        ),
        (
            "run",
            "{\"page\":\"/?x=1\"}",
            400,
            "an address without a query",
        ),
        (
            "run",
            "{\"page\":\"/\",\"arguments\":{\"x\":[1]}}",
            400,
            "must be a string, a number or a boolean",
        ),
        ("run", "[1]", 400, "the arguments must be a JSON object"),
        ("run", "{\"page\":\"/\"", 400, "the body is not valid JSON"),
        (
            "get",
            "{\"address\":\"double\"}",
            400,
            "must be an address of this site",
        ),
        (
            "get",
            "{\"address\":\"/.rusterpret/api/about\"}",
            400,
            "must be an address of this site",
        ),
        (
            "evaluate",
            "{\"source\":\"\",\"name\":\"../x.rs\"}",
            400,
            "a plain file name that ends in .rs",
        ),
        (
            "log",
            "{\"after\":-1}",
            400,
            "a whole number that is not negative",
        ),
        (
            "nothing",
            "{}",
            404,
            "there is nothing at /.rusterpret/api/nothing",
        ),
        (
            "describe",
            "{\"page\":\"/missing\"}",
            404,
            "Rusterpret looks for missing.rs and missing.html",
        ),
    ] {
        let reply = live.api(operation, arguments);
        assert_eq!(
            reply.status, status,
            "{operation} {arguments}: {}",
            reply.body
        );
        assert!(
            reply.body.starts_with("{\"error\":{\"kind\":\"") && reply.body.contains(expected),
            "{operation} {arguments}: {}",
            reply.body
        );
    }
    assert_eq!(live.get("/?x=4").body, "8");
}

#[test]
fn api_moves_files_and_removes_empty_folders() {
    let live = Live::interface(
        "api-move",
        &[
            ("index.rs", Live::DOUBLED),
            ("old/page.rs", Live::TRIPLED),
            ("keep.html", "<p>keep</p>\n"),
        ],
    );
    let expected = tripled::run(5).to_string();
    assert_eq!(live.get("/old/page?x=5").body, expected);
    let moved = live.api("move", r#"{"from":"old/page.rs","to":"new/deep/page.rs"}"#);
    assert_eq!(
        (moved.status, moved.body.as_str()),
        (
            200,
            r#"{"from":"old/page.rs","to":"new/deep/page.rs","moved":true}"#
        )
    );
    live.logged("moved old/page.rs to new/deep/page.rs");
    assert_eq!(live.get("/old/page?x=5").status, 404);
    assert_eq!(live.get("/new/deep/page?x=5").body, expected);
    let outside = live.directory.join("outside");
    fs::create_dir_all(&outside).expect("folder");
    std::os::unix::fs::symlink(&outside, live.site("link")).expect("link");
    for (arguments, status, kind, message) in [
        (
            r#"{"from":"index.rs","to":"keep.html"}"#,
            400,
            "invalid",
            "keep.html exists already, and `move` replaces nothing",
        ),
        (
            r#"{"from":"missing.rs","to":"x.rs"}"#,
            404,
            "missing",
            "there is no file missing.rs",
        ),
        (
            r#"{"from":"index.rs","to":"../x.rs"}"#,
            403,
            "denied",
            "../x.rs is not a file this server may touch",
        ),
        (
            r#"{"from":"../x.rs","to":"x.rs"}"#,
            403,
            "denied",
            "../x.rs is not a file this server may touch",
        ),
        (
            r#"{"from":"index.rs","to":"link/x.rs"}"#,
            403,
            "denied",
            "link/x.rs is not a file this server may touch",
        ),
        (
            r#"{"from":"index.rs","to":".hidden.rs"}"#,
            403,
            "denied",
            ".hidden.rs is not a file this server may touch",
        ),
        (
            r#"{"from":"new","to":"new/deep/inner"}"#,
            400,
            "invalid",
            "new/deep/inner lies inside new",
        ),
        (
            r#"{"from":"index.rs"}"#,
            400,
            "invalid",
            "the argument `to` is missing",
        ),
    ] {
        let reply = live.api("move", arguments);
        assert_eq!(
            (reply.status, reply.body),
            (
                status,
                format!(r#"{{"error":{{"kind":"{kind}","message":"{message}"}}}}"#)
            ),
            "{arguments}"
        );
    }
    assert!(fs::read_dir(&outside).expect("folder").next().is_none());
    assert_eq!(live.get("/?x=5").body, doubled::run(5).to_string());
    let folder = live.api("move", r#"{"from":"new","to":"shop"}"#);
    assert_eq!(folder.status, 200, "{}", folder.body);
    assert_eq!(live.get("/shop/deep/page?x=5").body, expected);
    let full = live.api("remove", r#"{"file":"shop"}"#);
    assert_eq!(
        (full.status, full.body.as_str()),
        (
            400,
            r#"{"error":{"kind":"invalid","message":"the folder shop is not empty"}}"#
        )
    );
    for file in ["shop/deep/page.rs", "shop/deep", "shop", "old"] {
        let removed = live.api("remove", &format!(r#"{{"file":"{file}"}}"#));
        assert_eq!(
            (removed.status, removed.body),
            (200, format!(r#"{{"file":"{file}","removed":true}}"#)),
            "{file}"
        );
    }
    assert!(!live.site("shop").exists() && !live.site("old").exists());
    let gone = live.api("remove", r#"{"file":"shop"}"#);
    assert_eq!(
        (gone.status, gone.body.as_str()),
        (
            404,
            r#"{"error":{"kind":"missing","message":"there is no file shop"}}"#
        )
    );
    let token = format!("Bearer {}", Live::TOKEN);
    let read = live.send(
        format!(
            "GET /.rusterpret/api/move?from=index.rs&to=x.rs HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nConnection: close\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(
        (read.status, read.body.as_str()),
        (
            400,
            r#"{"error":{"kind":"invalid","message":"`move` changes files and needs a POST request"}}"#
        )
    );
    assert!(live.site("index.rs").exists() && !live.site("x.rs").exists());
}

#[test]
fn api_is_closed_without_its_switch_its_token_and_its_own_origin() {
    let closed = Live::folder("api-closed", &[("index.rs", Live::DOUBLED)]);
    let token = format!("Bearer {}", Live::TOKEN);
    let reply = closed.post(
        "/.rusterpret/api/about",
        &[("Host", &closed.address), ("Authorization", &token)],
        b"",
    );
    assert_eq!(reply.status, 405, "{}", reply.body);
    assert_eq!(closed.get("/.rusterpret/api").status, 404);
    let announced = closed.send(
        format!(
            "POST /.rusterpret/api/write HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nContent-Type: application/json\r\nContent-Length: 4194305\r\n\r\n",
            closed.address
        )
        .as_bytes(),
    );
    assert_eq!(
        announced.status, 405,
        "without --api no body is looked at: {}",
        announced.body
    );
    let live = Live::interface("api-guard", &[("index.rs", Live::DOUBLED)]);
    let port = live.address.rsplit(':').next().expect("port").to_owned();
    let local = format!("localhost:{port}");
    let own = format!("http://{}", live.address);
    let json = ("Content-Type", "application/json");
    let key = ("Authorization", token.as_str());
    let host = ("Host", live.address.as_str());
    for (headers, body, status) in [
        (&[host, key, json][..], &b"{}"[..], 200),
        (&[("Host", local.as_str()), key, json], b"{}", 200),
        (&[host, key, json, ("Origin", own.as_str())], b"{}", 200),
        (&[host, key], b"", 200),
        (&[host, json], b"{}", 401),
        (&[host, ("Authorization", "Bearer wrong"), json], b"{}", 401),
        (
            &[host, ("Authorization", "Bearer acceptance-toke"), json],
            b"{}",
            401,
        ),
        (
            &[host, ("Authorization", "acceptance-token"), json],
            b"{}",
            401,
        ),
        (&[host, key, key, json], b"{}", 401),
        (&[("Host", "example.com"), key, json], b"{}", 403),
        (&[key, json], b"{}", 403),
        (&[host, host, key, json], b"{}", 403),
        (
            &[host, key, json, ("Origin", "http://example.com")],
            b"{}",
            403,
        ),
        (&[host, key, json, ("Origin", "null")], b"{}", 403),
        (&[host, key, ("Content-Type", "text/plain")], b"{}", 415),
        (&[host, key], b"{}", 415),
    ] {
        let reply = live.post("/.rusterpret/api/about", headers, body);
        assert_eq!(reply.status, status, "{headers:?}: {}", reply.body);
        assert_eq!(reply.header("content-type"), "application/json");
        assert_eq!(
            reply.body.starts_with("{\"name\":\"rusterpret\""),
            status == 200,
            "{}",
            reply.body
        );
    }
    let unauthorized = live.post("/.rusterpret/api/about", &[host, json], b"{}");
    assert_eq!(unauthorized.header("www-authenticate"), "Bearer");
    let changing = live.send(
        format!(
            "GET /.rusterpret/api/write?file=x.rs&content=x HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(changing.status, 400, "{}", changing.body);
    assert!(!live.site("x.rs").exists());
    let other = live.send(
        format!(
            "PUT /.rusterpret/api/about HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!((other.status, other.header("allow")), (405, "GET, POST"));
    let large = live.send(
        format!(
            "POST /.rusterpret/api/write HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nContent-Type: application/json\r\nContent-Length: 4194305\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(large.status, 413, "{}", large.body);
    let unread = live.send(
        format!(
            "POST /.rusterpret/api/write HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: 4194305\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(
        unread.status, 401,
        "a request without the token must be refused before its body is looked at: {}",
        unread.body
    );
    let page = live.send(
        format!(
            "POST / HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nContent-Length: 4194305\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(
        page.status, 415,
        "a page takes a form only when it is labelled as one, and the body is not read: {}",
        page.body
    );
    let heavy = vec![b'x'; 5 * 1024 * 1024];
    for (key, status) in [(token.as_str(), 413), ("Bearer wrong", 401)] {
        let head = format!(
            "POST /.rusterpret/api/write HTTP/1.1\r\nHost: {}\r\nAuthorization: {key}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            live.address,
            heavy.len()
        );
        let sent = live.send(&[head.as_bytes(), &heavy].concat());
        assert_eq!(
            sent.status, status,
            "the answer must arrive although the whole body was sent: {}",
            sent.body
        );
    }
    let mut waiting = TcpStream::connect(&live.address).expect("connection to rusterpret");
    waiting
        .set_read_timeout(Some(Duration::from_secs(60)))
        .expect("read timeout");
    waiting
        .write_all(
            format!(
                "POST /.rusterpret/api/about HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nContent-Type: application/json\r\nExpect: 100-continue\r\nContent-Length: 2\r\n\r\n",
                live.address
            )
            .as_bytes(),
        )
        .expect("head");
    let mut interim = [0u8; 25];
    waiting.read_exact(&mut interim).expect("interim answer");
    assert_eq!(&interim, b"HTTP/1.1 100 Continue\r\n\r\n");
    waiting.write_all(b"{}").expect("body");
    let mut answer = Vec::new();
    let _ = waiting.read_to_end(&mut answer);
    assert_eq!(Reply::parse(&answer).status, 200);
    let tabbed = live.send(
        format!(
            "GET /.rusterpret/api/about HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nOrigin: http://example.com\tx\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(tabbed.status, 403, "{}", tabbed.body);
    let chunked = live.send(
        format!(
            "POST /.rusterpret/api/about HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(chunked.status, 400, "{}", chunked.body);
    let outside = live.directory.join("outside.txt");
    fs::write(&outside, "outside\n").expect("file outside the site");
    fs::create_dir_all(live.directory.join("beside")).expect("folder outside the site");
    fs::write(live.directory.join("beside/secret.rs"), "secret\n").expect("file outside the site");
    fs::write(live.site(".env"), "KEY=1\n").expect("hidden file");
    fs::create_dir_all(live.site("sub/.git")).expect("hidden folder");
    fs::write(live.site("sub/.git/config"), "[core]\n").expect("hidden file");
    std::os::unix::fs::symlink(&outside, live.site("link.txt")).expect("link");
    std::os::unix::fs::symlink(live.directory.join("beside"), live.site("beside")).expect("link");
    std::os::unix::fs::symlink(live.directory.join("nowhere"), live.site("dangling"))
        .expect("link");
    for file in [
        "../outside.txt",
        "..",
        "/etc/passwd",
        ".env",
        "sub/.git/config",
        "sub/../../outside.txt",
        "sub//x.rs",
        "",
        "sub/",
        "a\\\\b.rs",
        "link.txt",
        "beside/secret.rs",
        "beside/new.rs",
        "dangling/new.rs",
        "dangling",
        "line\\nfeed.rs",
    ] {
        for (operation, arguments) in [
            ("read", format!("{{\"file\":\"{file}\"}}")),
            (
                "write",
                format!("{{\"file\":\"{file}\",\"content\":\"changed\"}}"),
            ),
            ("remove", format!("{{\"file\":\"{file}\"}}")),
        ] {
            let link = operation == "remove" && matches!(file, "link.txt" | "dangling");
            let reply = live.api(operation, &arguments);
            assert_eq!(
                reply.status,
                if link { 200 } else { 403 },
                "{operation} {file}: {}",
                reply.body
            );
        }
    }
    assert!(
        fs::symlink_metadata(live.site("link.txt")).is_err(),
        "of a link, `remove` deletes the link"
    );
    assert_eq!(fs::read_to_string(&outside).expect("outside"), "outside\n");
    assert_eq!(
        fs::read_to_string(live.directory.join("beside/secret.rs")).expect("beside"),
        "secret\n"
    );
    assert_eq!(
        fs::read_to_string(live.site(".env")).expect("hidden"),
        "KEY=1\n"
    );
    assert!(!live.directory.join("beside/new.rs").exists());
    assert!(!live.directory.join("nowhere").exists());
    Operations::refusals(&live);
    for file in [
        "lose",
        "zeiger",
        "quelllink",
        "datei.txt",
        "quelle.txt",
        "geschlossen.txt",
        ".probe",
        "ziel",
    ] {
        fs::remove_file(live.site(file)).expect("a file of the refusals");
    }
    let listed = live.api("pages", "{}").body;
    assert_eq!(
        listed,
        "{\"pages\":[{\"file\":\"index.rs\",\"address\":\"/\",\"kind\":\"program\"}],\"truncated\":false}"
    );
    let single = Live::start("api-single", Live::DOUBLED);
    drop(single);
}

#[test]
fn mcp_over_stdio_serves_both_eras_of_the_protocol() {
    let mut pipe = Pipe::open(
        "mcp-stdio",
        &[
            ("index.rs", Live::DOUBLED),
            ("text.rs", Live::COLLECTIONS),
            ("about.html", "<p>about</p>\n"),
        ],
    );
    let started = pipe.ask(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"1\"}}}",
    );
    assert!(
        started.starts_with(concat!(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{\"tools\":{},\"resources\":{},\"prompts\":{}},\"serverInfo\":{\"name\":\"rusterpret\",\"title\":\"Rusterpret\",\"version\":\"",
            env!("CARGO_PKG_VERSION"),
            "\"},\"instructions\":\""
        )),
        "{started}"
    );
    for (requested, answered) in [
        ("2025-06-18", "2025-06-18"),
        ("2024-11-05", "2024-11-05"),
        ("2026-07-28", "2025-11-25"),
        ("1999-01-01", "2025-11-25"),
    ] {
        let reply = pipe.ask(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":\"v\",\"method\":\"initialize\",\"params\":{{\"protocolVersion\":\"{requested}\",\"capabilities\":{{}},\"clientInfo\":{{\"name\":\"test\",\"version\":\"1\"}}}}}}"
        ));
        assert!(
            reply.starts_with(&format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":\"v\",\"result\":{{\"protocolVersion\":\"{answered}\","
            )),
            "{requested}: {reply}"
        );
    }
    pipe.tell("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}");
    pipe.tell(
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/cancelled\",\"params\":{\"requestId\":1}}",
    );
    pipe.tell("");
    assert_eq!(
        pipe.ask("{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}"),
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{}}"
    );
    let listed = pipe.ask("{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/list\"}");
    assert!(
        listed.starts_with(
            "{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{\"tools\":[{\"name\":\"about\","
        ),
        "{listed}"
    );
    assert_eq!(Wire::names(&listed), Wire::NAMES);
    for schema in ["inputSchema", "outputSchema"] {
        assert_eq!(
            listed
                .matches(&format!("\"{schema}\":{{\"type\":\"object\","))
                .count(),
            Wire::NAMES.len(),
            "{schema}"
        );
    }
    assert!(
        !listed.contains("resultType") && !listed.contains("ttlMs"),
        "{listed}"
    );
    let modern = pipe.ask(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/list\",\"params\":{{{}}}}}",
        Wire::META
    ));
    assert!(
        modern.starts_with(
            "{\"jsonrpc\":\"2.0\",\"id\":4,\"result\":{\"resultType\":\"complete\",\"tools\":["
        ),
        "{modern}"
    );
    assert!(
        modern.ends_with(concat!(
            "],\"ttlMs\":3600000,\"cacheScope\":\"public\",\"_meta\":{\"io.modelcontextprotocol/serverInfo\":{\"name\":\"rusterpret\",\"title\":\"Rusterpret\",\"version\":\"",
            env!("CARGO_PKG_VERSION"),
            "\"}}}}"
        )),
        "{modern}"
    );
    assert_eq!(
        modern
            .split("\"tools\":")
            .nth(1)
            .and_then(|rest| rest.split(",\"ttlMs\"").next()),
        listed
            .split("\"tools\":")
            .nth(1)
            .and_then(|rest| rest.strip_suffix("}}")),
        "both eras must list the same tools"
    );
    let discovered = pipe.ask(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":\"d\",\"method\":\"server/discover\",\"params\":{{{}}}}}",
        Wire::META
    ));
    assert!(
        discovered.starts_with("{\"jsonrpc\":\"2.0\",\"id\":\"d\",\"result\":{\"resultType\":\"complete\",\"supportedVersions\":[\"2026-07-28\"],\"capabilities\":{\"tools\":{},\"resources\":{},\"prompts\":{}},\"instructions\":\""),
        "{discovered}"
    );
    assert!(discovered.contains("\"ttlMs\":3600000,\"cacheScope\":\"public\",\"_meta\":{\"io.modelcontextprotocol/serverInfo\":"), "{discovered}");
    let mut id = 10;
    for x in [0, 7, -3, 1_073_741_824] {
        for meta in [false, true] {
            id += 1;
            let reply = pipe.ask(&Wire::call(
                id,
                "run",
                &format!("{{\"page\":\"/\",\"arguments\":{{\"x\":{x}}}}}"),
                meta,
            ));
            let opening = if meta {
                format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"resultType\":\"complete\",\"content\":[{{\"type\":\"text\",\"text\":\""
                )
            } else {
                format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"content\":[{{\"type\":\"text\",\"text\":\""
                )
            };
            assert!(reply.starts_with(&opening), "{reply}");
            assert!(reply.contains(",\"isError\":false"), "{reply}");
            let structured = &Wire::returned(&reply);
            assert_eq!(
                &Wire::text(&reply, "text"),
                structured,
                "the text block must be the serialized structured content"
            );
            match Live::native(|| doubled::run(x).to_string()) {
                Ok(expected) => assert_eq!(Wire::text(structured, "body"), expected, "x={x}"),
                Err(message) => {
                    assert!(structured.starts_with("{\"status\":500,"), "{structured}");
                    assert!(
                        Wire::text(structured, "body").ends_with(&message),
                        "{structured}"
                    );
                }
            }
        }
    }
    for x in [39, -7] {
        let reply = pipe.ask(&Wire::call(
            50,
            "run",
            &format!("{{\"page\":\"/text\",\"arguments\":{{\"x\":{x}}}}}"),
            true,
        ));
        assert_eq!(
            Wire::text(&Wire::returned(&reply), "body"),
            collections::run(x)
        );
    }
    let echo = "pub fn run(word: &str) -> String {\n    format!(\"{} {}\", word.chars().count(), word)\n}\n";
    let reply = pipe.ask(&Wire::call(
        60,
        "evaluate",
        &format!(
            "{{\"source\":{},\"arguments\":{{\"word\":\"gr\\u00fc\\u00df \\ud83d\\ude00 \\\"x\\\" \\/ \\\\\"}}}}",
            Wire::quoted(echo)
        ),
        false,
    ));
    assert_eq!(
        Wire::text(&Wire::returned(&reply), "body"),
        "14 grüß 😀 \"x\" / \\"
    );
    let failed = pipe.ask(&Wire::call(61, "read", "{\"file\":\"../x\"}", true));
    assert!(
        failed.contains("}],\"isError\":true") && !failed.contains("structuredContent"),
        "{failed}"
    );
    assert_eq!(
        Wire::text(&failed, "text"),
        "{\"error\":{\"kind\":\"denied\",\"message\":\"../x is not a file this server may touch\"}}"
    );
    let wrong = pipe.ask(&Wire::call(62, "run", "{\"page\":7}", false));
    assert!(
        wrong.contains("\"isError\":true")
            && wrong.contains("the argument `page` must be a string"),
        "{wrong}"
    );
    for (line, expected) in [
        (
            Wire::call(70, "nothing", "{}", false),
            "{\"jsonrpc\":\"2.0\",\"id\":70,\"error\":{\"code\":-32602,\"message\":\"Unknown tool: nothing\"}}",
        ),
        (
            String::from(
                "{\"jsonrpc\":\"2.0\",\"id\":71,\"method\":\"tools/call\",\"params\":{\"arguments\":{}}}",
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":71,\"error\":{\"code\":-32602,\"message\":\"Invalid params: `name` is missing\"}}",
        ),
        (
            String::from(
                "{\"jsonrpc\":\"2.0\",\"id\":72,\"method\":\"tools/call\",\"params\":{\"name\":\"run\",\"arguments\":[1]}}",
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":72,\"error\":{\"code\":-32602,\"message\":\"Invalid params: `arguments` must be an object\"}}",
        ),
        (
            String::from("{\"jsonrpc\":\"2.0\",\"id\":73,\"method\":\"completion/complete\"}"),
            "{\"jsonrpc\":\"2.0\",\"id\":73,\"error\":{\"code\":-32601,\"message\":\"Method not found: completion/complete\"}}",
        ),
        (
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":74,\"method\":\"ping\",\"params\":{{{}}}}}",
                Wire::META
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":74,\"error\":{\"code\":-32601,\"message\":\"Method not found: ping\"}}",
        ),
        (
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":75,\"method\":\"initialize\",\"params\":{{{}}}}}",
                Wire::META
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":75,\"error\":{\"code\":-32601,\"message\":\"Method not found: initialize\"}}",
        ),
        (
            String::from(
                "{\"jsonrpc\":\"2.0\",\"id\":76,\"method\":\"tools/list\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"1900-01-01\",\"io.modelcontextprotocol/clientCapabilities\":{}}}}",
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":76,\"error\":{\"code\":-32022,\"message\":\"Unsupported protocol version\",\"data\":{\"supported\":[\"2026-07-28\"],\"requested\":\"1900-01-01\"}}}",
        ),
        (
            String::from(
                "{\"jsonrpc\":\"2.0\",\"id\":77,\"method\":\"tools/list\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2026-07-28\"}}}",
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":77,\"error\":{\"code\":-32602,\"message\":\"Invalid params: `_meta` needs `io.modelcontextprotocol/clientCapabilities`\"}}",
        ),
        (
            String::from("{\"jsonrpc\":\"2.0\",\"id\":78,\"method\":\"server/discover\"}"),
            "{\"jsonrpc\":\"2.0\",\"id\":78,\"error\":{\"code\":-32602,\"message\":\"Invalid params: `_meta` needs `io.modelcontextprotocol/protocolVersion`\"}}",
        ),
        (
            String::from(
                "{\"jsonrpc\":\"2.0\",\"id\":79,\"method\":\"tools/list\",\"params\":{\"cursor\":\"next\"}}",
            ),
            "{\"jsonrpc\":\"2.0\",\"id\":79,\"error\":{\"code\":-32602,\"message\":\"Invalid params: `tools/list` has one page and takes no cursor\"}}",
        ),
        (
            String::from("{\"jsonrpc\":\"2.0\",\"id\":80,\"method\":\"tools/list\","),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}",
        ),
        (
            String::from("{\"jsonrpc\":\"2.0\",\"id\":81,\"method\":\"ping\",\"id\":82}"),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}",
        ),
        (
            String::from(
                "{\"jsonrpc\":\"2.0\",\"id\":83,\"method\":\"ping\",\"params\":{\"word\":\"\\ud83d\"}}",
            ),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}",
        ),
        (
            String::from("{\"jsonrpc\":\"2.0\",\"id\":84,\"method\":\"ping\",\"params\":[1,]}"),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}",
        ),
        (
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":85,\"method\":\"ping\",\"params\":{}{}}}",
                "[".repeat(100),
                "]".repeat(100)
            ),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}",
        ),
        (
            String::from("[{\"jsonrpc\":\"2.0\",\"id\":86,\"method\":\"ping\"}]"),
            "[{\"jsonrpc\":\"2.0\",\"id\":86,\"result\":{}}]",
        ),
        (
            String::from(
                "[{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"},{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"},{\"id\":2},{\"jsonrpc\":\"2.0\",\"id\":\"b\",\"method\":\"nothing\"}]",
            ),
            "[{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}},{\"jsonrpc\":\"2.0\",\"id\":2,\"error\":{\"code\":-32600,\"message\":\"Invalid request\"}},{\"jsonrpc\":\"2.0\",\"id\":\"b\",\"error\":{\"code\":-32601,\"message\":\"Method not found: nothing\"}}]",
        ),
        (
            String::from("[]"),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32600,\"message\":\"Invalid request: an array carries 1 to 16 messages\"}}",
        ),
        (
            format!(
                "[{}]",
                vec!["{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}"; 17].join(",")
            ),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32600,\"message\":\"Invalid request: an array carries 1 to 16 messages\"}}",
        ),
        (
            format!(
                "[{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}},{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{{{}}}}},{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"server/discover\"}}]",
                Wire::META
            ),
            "[{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}},{\"jsonrpc\":\"2.0\",\"id\":2,\"error\":{\"code\":-32600,\"message\":\"Invalid request: the revision 2026-07-28 has no arrays of messages\"}},{\"jsonrpc\":\"2.0\",\"id\":3,\"error\":{\"code\":-32600,\"message\":\"Invalid request: the revision 2026-07-28 has no arrays of messages\"}}]",
        ),
        (
            format!(
                "[{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}},{{\"jsonrpc\":\"2.0\",\"method\":\"notifications/cancelled\",\"params\":{{{}}}}}]",
                Wire::META
            ),
            "[{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}]",
        ),
        (
            String::from("[2]"),
            "[{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32600,\"message\":\"Invalid request\"}}]",
        ),
        (
            String::from("{\"id\":87,\"method\":\"ping\"}"),
            "{\"jsonrpc\":\"2.0\",\"id\":87,\"error\":{\"code\":-32600,\"message\":\"Invalid request\"}}",
        ),
        (
            String::from("{\"jsonrpc\":\"2.0\",\"id\":null,\"method\":\"ping\"}"),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32600,\"message\":\"Invalid request\"}}",
        ),
        (
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":88,\"method\":\"ping\",\"params\":{{\"filler\":\"{}\"}}}}",
                "x".repeat(4 * 1024 * 1024)
            ),
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32600,\"message\":\"Invalid request: the message is too large\"}}",
        ),
    ] {
        assert_eq!(
            pipe.ask(&line),
            expected,
            "{}",
            &line[..line.len().min(200)]
        );
    }
    let resources = pipe.ask(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":90,\"method\":\"resources/list\",\"params\":{{{}}}}}",
        Wire::META
    ));
    let root = fs::canonicalize(&pipe.site)
        .expect("site")
        .display()
        .to_string();
    assert!(
        resources.starts_with(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":90,\"result\":{{\"resultType\":\"complete\",\"resources\":[{{\"uri\":\"file://{root}/about.html\",\"name\":\"about.html\",\"mimeType\":\"text/html\"}},{{\"uri\":\"file://{root}/index.rs\",\"name\":\"index.rs\",\"mimeType\":\"text/x-rust\"}},{{\"uri\":\"file://{root}/text.rs\",\"name\":\"text.rs\",\"mimeType\":\"text/x-rust\"}}],\"ttlMs\":0,\"cacheScope\":\"private\","
        )),
        "{resources}"
    );
    let read = pipe.ask(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":91,\"method\":\"resources/read\",\"params\":{{\"uri\":\"file://{root}/text.rs\",{}}}}}",
        Wire::META
    ));
    assert!(
        read.contains("\"mimeType\":\"text/x-rust\",\"text\":\""),
        "{read}"
    );
    assert!(
        read.contains("\"ttlMs\":0,\"cacheScope\":\"private\""),
        "{read}"
    );
    assert_eq!(Wire::text(&read, "text"), Live::COLLECTIONS);
    for (uri, meta, code) in [
        (format!("file://{root}/missing.rs"), true, -32602),
        (format!("file://{root}/missing.rs"), false, -32002),
        (String::from("file:///etc/passwd"), true, -32602),
        (format!("file://{root}/../outside.txt"), true, -32602),
        (format!("file://{root}/%2E%2E/outside.txt"), true, -32602),
        (format!("file://{root}"), true, -32602),
        (String::from("https://example.com/index.rs"), false, -32002),
    ] {
        let meta = if meta {
            format!(",{}", Wire::META)
        } else {
            String::new()
        };
        let reply = pipe.ask(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":92,\"method\":\"resources/read\",\"params\":{{\"uri\":{}{meta}}}}}",
            Wire::quoted(&uri)
        ));
        assert_eq!(
            reply,
            format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":92,\"error\":{{\"code\":{code},\"message\":\"Resource not found\",\"data\":{{\"uri\":{}}}}}}}",
                Wire::quoted(&uri)
            )
        );
    }
    let templates =
        pipe.ask("{\"jsonrpc\":\"2.0\",\"id\":93,\"method\":\"resources/templates/list\"}");
    assert_eq!(
        templates,
        format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":93,\"result\":{{\"resourceTemplates\":[{{\"uriTemplate\":\"file://{root}/{{+path}}\",\"name\":\"file\",\"title\":\"A file of the served folder\",\"description\":\"Any file of the served folder by its path, for example index.rs or blog/post.rs.\"}}]}}}}"
        )
    );
    assert!(pipe.ended(), "the server must end when its input closes");
}

#[test]
fn mcp_results_fit_the_schemas_the_tools_announce() {
    let mut pipe = Pipe::open(
        "mcp-schemas",
        &[
            ("index.rs", Live::DOUBLED),
            ("text.rs", Live::COLLECTIONS),
            ("page.rs", Live::TRIPLED),
            ("page.html", "<p>page</p>\n"),
            (
                "broken.rs",
                "pub fn run(x: i32) -> i32 {\n    x + \"one\"\n}\n",
            ),
            ("blog/index.rs", Live::DOUBLED),
            ("vorgang.rs", Live::VORGANG),
        ],
    );
    fs::write(pipe.site.join("blob.bin"), [0xFFu8, 0x00, 0x10]).expect("binary file");
    let listed = Parsed::parse(&pipe.ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#));
    let tools = listed.get("result").get("tools").items();
    let schema = |tool: &str, member: &str| {
        tools
            .iter()
            .find(|listed| listed.get("name").text() == tool)
            .unwrap_or_else(|| panic!("no tool {tool}"))
            .get(member)
    };
    for tool in tools {
        for member in ["inputSchema", "outputSchema"] {
            assert_eq!(tool.get(member).get("type").text(), "object", "{tool:?}");
        }
    }
    let wrong = Parsed::parse(
        r#"{"status":"200","content_type":"text/plain","headers":{"X":1},"body":"","encoding":"hex","bytes":0,"truncated":false,"extra":1}"#,
    );
    assert_eq!(
        wrong.faults(schema("run", "outputSchema"), "result"),
        [
            "result.status is string and not integer",
            "result.headers.X is integer and not string",
            "result.encoding is Text(\"hex\") and none of [Text(\"utf-8\"), Text(\"base64\")]",
            "result lacks printed",
            "result lacks printed_bytes",
            "result has the unknown member extra",
        ]
    );
    let source = "pub fn run(x: i32) -> i32 {\n    x - 1\n}\n";
    let calls = [
        ("about", String::from("{}")),
        ("pages", String::from("{}")),
        ("describe", String::from(r#"{"page":"/"}"#)),
        ("describe", String::from(r#"{"page":"/broken"}"#)),
        ("describe", String::from(r#"{"page":"/page"}"#)),
        ("describe", String::from(r#"{"page":"/blob.bin"}"#)),
        ("describe", String::from(r#"{"page":"/blog"}"#)),
        ("run", String::from(r#"{"page":"/","arguments":{"x":21}}"#)),
        (
            "run",
            String::from(r#"{"page":"/","arguments":{"x":1073741824}}"#),
        ),
        (
            "run",
            String::from(r#"{"page":"/broken","arguments":{"x":1}}"#),
        ),
        ("get", String::from(r#"{"address":"/blob.bin"}"#)),
        ("get", String::from(r#"{"address":"/missing"}"#)),
        (
            "evaluate",
            format!(
                r#"{{"source":{},"arguments":{{"x":5}}}}"#,
                Wire::quoted(source)
            ),
        ),
        ("read", String::from(r#"{"file":"index.rs"}"#)),
        ("read", String::from(r#"{"file":"blob.bin"}"#)),
        (
            "write",
            format!(
                r#"{{"file":"made/new.rs","content":{}}}"#,
                Wire::quoted(source)
            ),
        ),
        (
            "move",
            String::from(r#"{"from":"made/new.rs","to":"made/renamed.rs"}"#),
        ),
        ("remove", String::from(r#"{"file":"made/renamed.rs"}"#)),
        ("remove", String::from(r#"{"file":"made"}"#)),
        ("log", String::from("{}")),
        ("log", String::from(r#"{"after":0,"limit":3}"#)),
        ("describe", String::from(r#"{"page":"/vorgang"}"#)),
        (
            "run",
            String::from(r#"{"page":"/vorgang","form":{"id":"A-101"}}"#),
        ),
        (
            "evaluate",
            format!(
                r#"{{"source":{},"form":{{"text":"a b","count":3,"sure":true}}}}"#,
                Wire::quoted(Live::FORM)
            ),
        ),
    ];
    let mut called: Vec<&str> = Vec::new();
    let mut results = Vec::new();
    for (index, (tool, arguments)) in calls.iter().enumerate() {
        assert_eq!(
            Parsed::parse(arguments).faults(schema(tool, "inputSchema"), "arguments"),
            Vec::<String>::new(),
            "{tool} {arguments}"
        );
        let id = u32::try_from(index).expect("a small number") + 10;
        let reply = Parsed::parse(&pipe.ask(&Wire::call(id, tool, arguments, index % 2 == 0)));
        let result = reply.get("result");
        assert_eq!(
            result.get("isError"),
            &Parsed::Flag(false),
            "{tool} {arguments}: {result:?}"
        );
        let structured = result.get("structuredContent").clone();
        assert_eq!(
            structured.faults(schema(tool, "outputSchema"), "result"),
            Vec::<String>::new(),
            "{tool} {arguments}"
        );
        assert_eq!(
            Parsed::parse(result.get("content").items()[0].get("text").text()),
            structured,
            "{tool} {arguments}: the text block must be the structured content"
        );
        if !called.contains(tool) {
            called.push(tool);
        }
        results.push(structured);
    }
    let names: Vec<&str> = tools.iter().map(|tool| tool.get("name").text()).collect();
    assert_eq!(called, names, "every tool must have been called");
    assert_eq!(results[0].get("address"), &Parsed::Null);
    assert_eq!(results[2].get("state").text(), "ready");
    assert_eq!(results[3].get("state").text(), "diagnostic");
    assert!(
        results[3]
            .get("report")
            .text()
            .starts_with("rusterpret: broken.rs does not compile.\n\nerror[E0277]")
    );
    assert_eq!(results[4].get("hides").text(), "page.html");
    assert_eq!(results[5].get("kind").text(), "file");
    assert_eq!(
        (
            results[6].get("kind").text(),
            results[6].get("location").text()
        ),
        ("moved", "/blog/")
    );
    assert_eq!(results[7].get("body").text(), doubled::run(21).to_string());
    assert_eq!(
        results[8].get("status"),
        &Parsed::Number(String::from("500"))
    );
    assert_eq!(
        results[9].get("status"),
        &Parsed::Number(String::from("500"))
    );
    assert_eq!(results[10].get("encoding").text(), "base64");
    assert_eq!(
        results[11].get("status"),
        &Parsed::Number(String::from("404"))
    );
    assert_eq!(results[12].get("body").text(), "4");
    assert_eq!(results[14].get("encoding").text(), "base64");
    assert_eq!(results[16].get("moved"), &Parsed::Flag(true));
    assert_eq!(results[18].get("removed"), &Parsed::Flag(true));
    assert!(!pipe.site.join("made").exists());
    assert_eq!(results[20].get("lines").items().len(), 3);
    assert_eq!(results[21].get("returns").text(), "response");
    assert_eq!(results[21].get("form").get("returns").text(), "response");
    let posted = vorgang::post("A-101");
    assert_eq!(
        (
            results[22].get("status"),
            results[22].get("headers").get("Location").text(),
            results[22].get("body").text()
        ),
        (
            &Parsed::Number(posted.status.to_string()),
            posted.location.as_deref().unwrap_or(""),
            posted.body.as_str()
        )
    );
    let evaluated = form::post("a b", None, 3, true);
    assert_eq!(
        (
            results[23].get("status"),
            results[23].get("headers").get("Location").text(),
            results[23].get("body").text()
        ),
        (
            &Parsed::Number(evaluated.status.to_string()),
            evaluated.location.as_deref().unwrap_or(""),
            evaluated.body.as_str()
        )
    );

    let refused = Parsed::parse(&pipe.ask(&Wire::call(
        90,
        "move",
        r#"{"from":"index.rs","to":"text.rs"}"#,
        false,
    )));
    let result = refused.get("result");
    assert_eq!(result.names(), ["content", "isError"]);
    assert_eq!(result.get("isError"), &Parsed::Flag(true));
    assert_eq!(
        Parsed::parse(result.get("content").items()[0].get("text").text()),
        Parsed::parse(
            r#"{"error":{"kind":"invalid","message":"text.rs exists already, and `move` replaces nothing"}}"#
        )
    );
}

#[test]
fn mcp_prompts_lead_through_the_tools() {
    let files = [("index.rs", Live::DOUBLED)];
    let mut pipe = Pipe::open("mcp-prompts", &files);
    let listed = Parsed::parse(&pipe.ask(r#"{"jsonrpc":"2.0","id":1,"method":"prompts/list"}"#));
    assert_eq!(listed.get("result").names(), ["prompts"]);
    let prompts = listed.get("result").get("prompts").items();
    let names: Vec<&str> = prompts
        .iter()
        .map(|prompt| prompt.get("name").text())
        .collect();
    assert_eq!(names, ["new-page", "fix-page", "explain-page"]);
    let modern = Parsed::parse(&pipe.ask(&format!(
        r#"{{"jsonrpc":"2.0","id":2,"method":"prompts/list","params":{{{}}}}}"#,
        Wire::META
    )));
    assert_eq!(
        modern.get("result").names(),
        ["resultType", "prompts", "ttlMs", "cacheScope", "_meta"]
    );
    assert_eq!(modern.get("result").get("prompts").items(), prompts);
    let tools = Parsed::parse(&pipe.ask(r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#));
    let mut known = vec!["pub fn run", "String", "ready"];
    known.extend(Entry::SAID);
    for tool in tools.get("result").get("tools").items() {
        known.push(tool.get("name").text());
        known.extend(tool.get("outputSchema").get("properties").names());
    }
    for (index, prompt) in prompts.iter().enumerate() {
        let name = prompt.get("name").text();
        let arguments: Vec<String> = prompt
            .get("arguments")
            .items()
            .iter()
            .map(|argument| {
                assert_eq!(argument.get("required"), &Parsed::Flag(true), "{name}");
                let argument = argument.get("name").text();
                format!(
                    "{}:{}",
                    Wire::quoted(argument),
                    Wire::quoted(&format!("<{argument}>"))
                )
            })
            .collect();
        let message = |meta: &str| {
            format!(
                r#"{{"jsonrpc":"2.0","id":{},"method":"prompts/get","params":{{"name":"{name}","arguments":{{{}}}{meta}}}}}"#,
                index + 10,
                arguments.join(",")
            )
        };
        let reply = Parsed::parse(&pipe.ask(&message("")));
        let result = reply.get("result");
        assert_eq!(result.names(), ["description", "messages"], "{name}");
        assert_eq!(result.get("description"), prompt.get("description"));
        let messages = result.get("messages").items();
        assert_eq!(messages.len(), 1, "{name}");
        assert_eq!(messages[0].get("role").text(), "user");
        assert_eq!(messages[0].get("content").get("type").text(), "text");
        let text = messages[0].get("content").get("text").text();
        assert!(!text.contains(['{', '}']), "{name}: {text}");
        for argument in prompt.get("arguments").items() {
            let value = format!("<{}>", argument.get("name").text());
            assert!(text.contains(&value), "{name} must use {value}: {text}");
        }
        for word in text.split('`').skip(1).step_by(2) {
            assert!(
                known.contains(&word),
                "the prompt {name} names `{word}`, which no tool and no result has"
            );
        }
        let later = Parsed::parse(&pipe.ask(&message(&format!(",{}", Wire::META))));
        assert_eq!(
            later.get("result").names(),
            ["resultType", "description", "messages", "_meta"],
            "{name}"
        );
        assert_eq!(later.get("result").get("messages").items(), messages);
    }
    let literal = Parsed::parse(&pipe.ask(
        r#"{"jsonrpc":"2.0","id":20,"method":"prompts/get","params":{"name":"new-page","arguments":{"address":"/{purpose}","purpose":"P {address}"}}}"#,
    ));
    let text = literal.get("result").get("messages").items()[0]
        .get("content")
        .get("text")
        .text()
        .to_owned();
    assert!(
        text.starts_with(
            "Create a Rusterpret page at the address /{purpose}. It shall do this: P {address}\n"
        ),
        "{text}"
    );
    for (params, message) in [
        (r#"{"name":"nothing"}"#, "Unknown prompt: nothing"),
        (r#"{}"#, "Invalid params: `name` is missing"),
        (
            r#"{"name":"fix-page"}"#,
            "Invalid params: the prompt `fix-page` needs the argument `page`",
        ),
        (
            r#"{"name":"fix-page","arguments":{"page":"  "}}"#,
            "Invalid params: the prompt `fix-page` needs the argument `page`",
        ),
        (
            r#"{"name":"fix-page","arguments":{"page":"/","x":"1"}}"#,
            "Invalid params: the prompt `fix-page` takes no argument `x`",
        ),
        (
            r#"{"name":"fix-page","arguments":{"page":7}}"#,
            "Invalid params: the argument `page` must be a string",
        ),
        (
            r#"{"name":"fix-page","arguments":["/"]}"#,
            "Invalid params: `arguments` must be an object",
        ),
        (
            r#"{"cursor":"2"}"#,
            "Invalid params: `prompts/list` has one page and takes no cursor",
        ),
    ] {
        let method = if params.contains("cursor") {
            "prompts/list"
        } else {
            "prompts/get"
        };
        let reply = Parsed::parse(&pipe.ask(&format!(
            r#"{{"jsonrpc":"2.0","id":30,"method":"{method}","params":{params}}}"#
        )));
        let error = reply.get("error");
        assert_eq!(
            error.get("code"),
            &Parsed::Number(String::from("-32602")),
            "{params}"
        );
        assert_eq!(error.get("message").text(), message, "{params}");
    }

    let live = Live::interface("mcp-prompts-http", &files);
    let asked = format!(
        r#"{{"jsonrpc":"2.0","id":40,"method":"prompts/get","params":{{"name":"fix-page","arguments":{{"page":"/double"}},{}}}}}"#,
        Wire::META
    );
    let over_http = live.mcp(
        &[
            Wire::VERSION,
            ("Mcp-Method", "prompts/get"),
            ("Mcp-Name", "fix-page"),
        ],
        &asked,
    );
    assert_eq!(over_http.status, 200, "{}", over_http.body);
    assert_eq!(
        Parsed::parse(&over_http.body),
        Parsed::parse(&pipe.ask(&asked))
    );
    let mismatched = live.mcp(
        &[
            Wire::VERSION,
            ("Mcp-Method", "prompts/get"),
            ("Mcp-Name", "new-page"),
        ],
        &asked,
    );
    assert_eq!(mismatched.status, 400, "{}", mismatched.body);
    assert_eq!(
        Parsed::parse(&mismatched.body)
            .get("error")
            .get("message")
            .text(),
        "Header mismatch: Mcp-Name header value 'new-page' does not match body value 'fix-page'"
    );
}

#[test]
fn mcp_with_a_port_shows_the_site_to_a_browser_too() {
    let mut pipe = Pipe::started(
        "mcp-port",
        &[("index.rs", Live::DOUBLED)],
        "",
        &["--port", "0", "--api"],
    );
    let about = Parsed::parse(&pipe.ask(&Wire::call(1, "about", "{}", false)));
    let about = about.get("result").get("structuredContent");
    let host = about
        .get("address")
        .text()
        .strip_prefix("http://")
        .and_then(|rest| rest.strip_suffix('/'))
        .expect("an address")
        .to_owned();
    let get = |target: &str| {
        Live::exchange(
            &host,
            format!("GET {target} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
    };
    let first = get("/?x=21");
    assert_eq!(
        (first.status, first.body),
        (200, doubled::run(21).to_string())
    );
    let written = Parsed::parse(&pipe.ask(&Wire::call(
        2,
        "write",
        &format!(
            r#"{{"file":"index.rs","content":{}}}"#,
            Wire::quoted(Live::TRIPLED)
        ),
        false,
    )));
    assert_eq!(
        written.get("result").get("isError"),
        &Parsed::Flag(false),
        "{written:?}"
    );
    let second = get("/?x=21");
    assert_eq!(
        (second.status, second.body),
        (200, tripled::run(21).to_string())
    );
    let log = Parsed::parse(&pipe.ask(&Wire::call(3, "log", "{}", false)));
    let lines: Vec<&str> = log
        .get("result")
        .get("structuredContent")
        .get("lines")
        .items()
        .iter()
        .map(|line| line.get("text").text())
        .collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.starts_with("GET /?x=21 -> 200"))
            .count(),
        2,
        "{lines:?}"
    );
    assert!(
        lines.contains(&format!("http://{host}/").as_str()),
        "{lines:?}"
    );
    let request = format!(
        "POST /.rusterpret/api/about HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}",
        Live::TOKEN
    );
    let direct = Live::exchange(&host, request.as_bytes());
    assert_eq!(direct.status, 200, "{}", direct.body);
    let again = Parsed::parse(&pipe.ask(&Wire::call(4, "about", "{}", false)));
    assert_eq!(
        &Parsed::parse(&direct.body),
        again.get("result").get("structuredContent")
    );
    assert!(pipe.ended(), "the server must end when its input closes");
    assert!(
        TcpStream::connect(&host).is_err(),
        "the port must be closed when the server has ended"
    );

    let mut closed = Pipe::started(
        "mcp-port-closed",
        &[("index.rs", Live::DOUBLED)],
        "",
        &["--port", "0"],
    );
    let about = Parsed::parse(&closed.ask(&Wire::call(1, "about", "{}", false)));
    let host = about
        .get("result")
        .get("structuredContent")
        .get("address")
        .text()
        .strip_prefix("http://")
        .and_then(|rest| rest.strip_suffix('/'))
        .expect("an address")
        .to_owned();
    let request = format!(
        "POST /.rusterpret/api/about HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}",
        Live::TOKEN
    );
    assert_eq!(
        Live::exchange(&host, request.as_bytes()).status,
        405,
        "without --api the interface must stay closed"
    );
}

#[test]
fn a_page_reads_nothing_outside_the_served_folder_while_the_interface_is_on() {
    let files = [
        ("index.rs", Live::DOUBLED),
        ("note.txt", "inside\n"),
        (
            "helper.rs",
            "pub fn word() -> &'static str {\n    \"from-the-helper\"\n}\n",
        ),
        ("blog/post.rs", Live::DOUBLED),
        (".env", "hidden-secret"),
        ("blog/.git/config", "hidden-secret"),
    ];
    let secret = "outside-secret";
    let refused = "the file is not one the interface for programs can read";
    let prepare = |directory: &std::path::Path| {
        fs::write(directory.join("outside.txt"), secret).expect("file");
        fs::write(
            directory.join("outside.rs"),
            format!("pub const WORD: &str = \"{secret}\";\n"),
        )
        .expect("file");
        for (target, link) in [
            (directory.join("outside.txt"), "site/link.txt"),
            (directory.join("site/.env"), "site/visible.txt"),
            (directory.join("site/blog/.git"), "site/gitlink"),
        ] {
            std::os::unix::fs::symlink(target, directory.join(link)).expect("link");
        }
    };
    let text = |call: &str| format!("pub fn run() -> String {{\n    String::from({call})\n}}\n");
    let asked = |source: &str| format!("{{\"source\":{}}}", Wire::quoted(source));
    let status = |number: u16| Parsed::Number(number.to_string());
    let module = "mod helper;\n\npub fn run() -> String {\n    String::from(helper::word())\n}\n";
    let stolen = "#[path = \"../outside.rs\"]\nmod stolen;\n\npub fn run() -> String {\n    String::from(stolen::WORD)\n}\n";
    let dotted = "#[path = \".env\"]\nmod dotted;\n\npub fn run() -> i32 {\n    1\n}\n";
    let probe = |name: &str| text(&format!("option_env!(\"{name}\").unwrap_or(\"hidden\")"));

    let live = Live::interface("confined", &files);
    prepare(&live.directory);
    let site = live.site("").display().to_string();
    let site = site.trim_end_matches('/');
    let absolute = live.directory.join("outside.txt").display().to_string();
    let evaluate = |source: &str| {
        let reply = live.api("evaluate", &asked(source));
        assert_eq!(reply.status, 200, "{}", reply.body);
        let answer = Parsed::parse(&reply.body);
        (
            answer.get("status").clone(),
            answer.get("body").text().to_owned(),
        )
    };
    for call in [
        String::from("include_str!(\"note.txt\")"),
        String::from("include_str!(\"blog/../note.txt\")"),
        format!("include_str!(\"{site}/note.txt\")"),
        format!("include_str!(\"/usr/../{site}/note.txt\")"),
        format!("include_str!(\"/no-such-folder/../{site}/note.txt\")"),
    ] {
        assert_eq!(
            evaluate(&text(&call)),
            (status(200), String::from("inside\n")),
            "{call}"
        );
    }
    assert_eq!(
        evaluate(module),
        (status(200), String::from("from-the-helper"))
    );
    for call in [
        String::from("include_str!(\"../outside.txt\")"),
        format!("include_str!({absolute:?})"),
        String::from("include_str!(\"link.txt\")"),
        String::from("include_str!(\"../missing.txt\")"),
        String::from("std::str::from_utf8(include_bytes!(\"../outside.txt\")).unwrap_or(\"\")"),
        String::from("include_str!(\".env\")"),
        String::from("include_str!(\"blog/.git/config\")"),
        String::from("include_str!(\"visible.txt\")"),
        String::from("include_str!(\"gitlink/config\")"),
    ] {
        let (found, body) = evaluate(&text(&call));
        assert_eq!(found, status(500), "{call}: {body}");
        assert!(body.contains(refused), "{call}: {body}");
        assert!(!body.contains("secret"), "{call}: {body}");
    }
    for source in [stolen, dotted] {
        let (found, body) = evaluate(source);
        assert_eq!(found, status(500), "{body}");
        assert!(!body.contains("secret"), "{body}");
    }
    for name in ["RUSTERPRET_PROBE", "RUSTERPRET_TOKEN", "PATH", "HOME"] {
        assert_eq!(
            evaluate(&probe(name)),
            (status(200), String::from("hidden")),
            "{name}"
        );
    }
    let toolchain = Command::new("rustc")
        .args(["--print", "sysroot"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("rustc must run");
    let toolchain = String::from_utf8_lossy(&toolchain.stdout).trim().to_owned();
    let count = |file: &str| {
        format!("pub fn run() -> usize {{\n    include_bytes!(\"{toolchain}/{file}\").len()\n}}\n")
    };
    let (found, body) = evaluate(&count("bin/rustc"));
    assert_eq!(found, status(500), "{body}");
    assert!(body.contains(refused), "{body}");
    let library = "lib/rustlib/src/rust/library/core/src/lib.rs";
    let length = fs::metadata(format!("{toolchain}/{library}"))
        .expect("the sources of the standard library")
        .len();
    assert_eq!(
        evaluate(&count(library)),
        (status(200), length.to_string()),
        "diagnostics quote the sources of the standard library, so they stay readable"
    );
    let waiting = live.api(
        "write",
        &format!(
            "{{\"file\":\"waits.rs\",\"content\":{}}}",
            Wire::quoted(&text("include_str!(\"later.txt\")"))
        ),
    );
    assert_eq!(waiting.status, 200, "{}", waiting.body);
    std::os::unix::fs::symlink(live.site(".env"), live.site("later.txt")).expect("link");
    let early = live.get("/waits");
    assert_eq!(early.status, 500, "{}", early.body);
    assert!(
        early.body.contains("It was not shown: ") && early.body.contains("later.txt"),
        "{}",
        early.body
    );
    assert!(!early.body.contains("secret"), "{}", early.body);
    fs::remove_file(live.site("later.txt")).expect("the link is removed");
    fs::write(live.site("later.txt"), "now a file").expect("file");
    let late = live.get("/waits");
    assert_eq!(
        (late.status, late.body.as_str()),
        (200, "now a file"),
        "a refusal must not be kept when the file can be read now"
    );
    for (operation, arguments) in [
        ("read", "{\"file\":\"visible.txt\"}"),
        (
            "write",
            "{\"file\":\"visible.txt\",\"content\":\"changed\"}",
        ),
        ("write", "{\"file\":\"gitlink/new.txt\",\"content\":\"x\"}"),
        ("write", "{\"file\":\"link.txt\",\"content\":\"changed\"}"),
        (
            "move",
            "{\"from\":\"note.txt\",\"to\":\"gitlink/note.txt\"}",
        ),
    ] {
        let reply = live.api(operation, arguments);
        assert_eq!(reply.status, 403, "{operation} {arguments}: {}", reply.body);
    }
    assert_eq!(
        fs::read_to_string(live.site(".env")).expect("hidden file"),
        "hidden-secret"
    );
    assert!(!live.site("blog/.git/new.txt").exists() && live.site("note.txt").exists());
    let moving = live.api("move", "{\"from\":\"visible.txt\",\"to\":\"seen.txt\"}");
    assert_eq!(moving.status, 400, "{}", moving.body);
    assert_eq!(
        Wire::text(&moving.body, "message"),
        "visible.txt is a link, and `move` moves no links: where a link leads depends on where it lies"
    );
    for link in ["visible.txt", "link.txt", "gitlink"] {
        let removed = live.api("remove", &format!("{{\"file\":\"{link}\"}}"));
        assert_eq!(removed.status, 200, "{link}: {}", removed.body);
        assert!(fs::symlink_metadata(live.site(link)).is_err(), "{link}");
    }
    assert_eq!(
        fs::read_to_string(live.directory.join("outside.txt")).expect("file outside"),
        secret
    );
    assert_eq!(
        fs::read_to_string(live.site("blog/.git/config")).expect("hidden file"),
        "hidden-secret"
    );
    let written = live.api(
        "write",
        &format!(
            "{{\"file\":\"leak.rs\",\"content\":{}}}",
            Wire::quoted(&text("include_str!(\"../outside.txt\")"))
        ),
    );
    assert_eq!(written.status, 200, "{}", written.body);
    let page = live.get("/leak");
    assert_eq!(
        (page.status, page.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        page.body
    );
    assert!(!page.body.contains(secret), "{}", page.body);
    let broken = live.get("/?x=1073741824");
    assert_eq!(broken.status, 500, "{}", broken.body);

    for (target, alone) in [("", false), ("index.rs", true)] {
        let mut pipe = Pipe::started(&format!("confined-pipe-{alone}"), &files, target, &[]);
        let directory = pipe.site.parent().expect("folder").to_path_buf();
        prepare(&directory);
        let mut ask = |id: u32, source: &str| {
            let reply =
                Parsed::parse(&pipe.ask(&Wire::call(id, "evaluate", &asked(source), false)));
            let answer = reply.get("result").get("structuredContent");
            (
                answer.get("status").clone(),
                answer.get("body").text().to_owned(),
            )
        };
        for (id, source, expected) in [
            (1, text("include_str!(\"note.txt\")"), "inside\n"),
            (2, String::from(module), "from-the-helper"),
        ] {
            let (found, body) = ask(id, &source);
            if alone {
                assert_eq!(found, status(500), "{source}: {body}");
                assert!(!body.contains(expected), "{source}: {body}");
                assert!(body.contains("It was not shown: "), "{source}: {body}");
            } else {
                assert_eq!((found, body.as_str()), (status(200), expected), "{source}");
            }
        }
        for (id, call) in [
            (3, "include_str!(\"../outside.txt\")"),
            (4, "include_str!(\".env\")"),
        ] {
            let (found, body) = ask(id, &text(call));
            assert_eq!(found, status(500), "{target} {call}: {body}");
            assert!(!body.contains("secret"), "{target} {call}: {body}");
        }
        assert_eq!(
            ask(5, &probe("RUSTERPRET_PROBE")),
            (status(200), String::from("hidden")),
            "{target}"
        );
        assert_eq!(
            ask(6, "pub fn run() -> i32 {\n    7\n}\n"),
            (status(200), String::from("7")),
            "{target}"
        );
    }

    let plain = Live::folder("unconfined", &files);
    prepare(&plain.directory);
    fs::write(
        plain.site("leak.rs"),
        text("include_str!(\"../outside.txt\")"),
    )
    .expect("page");
    let open = plain.get("/leak");
    assert_eq!((open.status, open.body.as_str()), (200, secret));
    fs::write(plain.site("probe.rs"), probe("RUSTERPRET_PROBE")).expect("page");
    assert_eq!(plain.get("/probe").body, "visible");
}

#[test]
fn pages_lists_what_answers_and_follows_no_link_to_a_folder() {
    let live = Live::interface(
        "api-pages",
        &[
            ("index.rs", Live::DOUBLED),
            ("a/x.txt", "x\n"),
            ("b/y.txt", "y\n"),
            ("c/z.txt", "z\n"),
            ("sub/page.rs", Live::TRIPLED),
            ("sub/page.html", "<p>page</p>\n"),
            ("UP.RS", Live::DOUBLED),
            ("README", "read me\n"),
            ("README.rs", Live::DOUBLED),
            ("@at.rs", "pub fn run() -> i32 {\n    5\n}\n"),
            ("twin", "twin\n"),
            ("twin.html", "<p>twin</p>\n"),
            ("code.rs.html", "<p>code</p>\n"),
            ("Hello.rs", "pub fn run() -> i32 {\n    7\n}\n"),
            ("cafe\u{301}.txt", "decomposed\n"),
            ("2024/plain.txt", "digits\n"),
        ],
    );
    for (target, link) in [
        (".", "a/self"),
        ("../b", "a/to-b"),
        ("../c", "a/to-c"),
        ("../a", "b/to-a"),
        ("../c", "b/to-c"),
        ("../a", "c/to-a"),
        ("../b", "c/to-b"),
        ("a/x.txt", "linked.txt"),
    ] {
        std::os::unix::fs::symlink(target, live.site(link)).expect("link");
    }
    let started = Instant::now();
    let listed = Parsed::parse(&live.api("pages", "{}").body);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "links in a circle must not be followed"
    );
    let pages: Vec<(String, Option<String>, String)> = listed
        .get("pages")
        .items()
        .iter()
        .map(|page| {
            let address = match page.get("address") {
                Parsed::Null => None,
                address => Some(address.text().to_owned()),
            };
            (
                page.get("file").text().to_owned(),
                address,
                page.get("kind").text().to_owned(),
            )
        })
        .collect();
    let entry = |file: &str, address: Option<&str>, kind: &str| {
        (file.to_owned(), address.map(str::to_owned), kind.to_owned())
    };
    assert_eq!(
        pages,
        [
            entry("2024/plain.txt", Some("/2024/plain.txt"), "file"),
            entry("@at.rs", Some("/%40at"), "program"),
            entry("Hello.rs", Some("/Hello"), "program"),
            entry("README", None, "file"),
            entry("README.rs", Some("/README"), "program"),
            entry("UP.RS", None, "file"),
            entry("a/x.txt", Some("/a/x.txt"), "file"),
            entry("b/y.txt", Some("/b/y.txt"), "file"),
            entry("c/z.txt", Some("/c/z.txt"), "file"),
            entry("cafe\u{301}.txt", Some("/cafe%CC%81.txt"), "file"),
            entry("code.rs.html", Some("/code.rs.html"), "file"),
            entry("index.rs", Some("/"), "program"),
            entry("linked.txt", Some("/linked.txt"), "file"),
            entry("sub/page.html", Some("/sub/page.html"), "file"),
            entry("sub/page.rs", Some("/sub/page"), "program"),
            entry("twin", Some("/twin"), "file"),
            entry("twin.html", Some("/twin.html"), "file"),
        ]
    );
    assert_eq!(listed.get("truncated"), &Parsed::Flag(false));
    let hidden = listed
        .get("pages")
        .items()
        .iter()
        .find(|page| page.get("file").text() == "sub/page.html")
        .expect("the page")
        .get("hidden_by")
        .text()
        .to_owned();
    assert_eq!(hidden, "sub/page.rs");
    let bare = listed
        .get("pages")
        .items()
        .iter()
        .find(|page| page.get("file").text() == "README")
        .expect("the file without an extension")
        .get("hidden_by")
        .text()
        .to_owned();
    assert_eq!(bare, "README.rs");
    let described = live.api("describe", r#"{"page":"/README"}"#);
    assert!(
        described.body.contains("\"hides\":\"README\""),
        "{}",
        described.body
    );
    assert_eq!(
        live.api("read", &format!("{{\"file\":\"{hidden}\"}}"))
            .status,
        200
    );
    for (file, address, _) in &pages {
        let answer = address.as_ref().map(|address| live.get(address).status);
        assert_ne!(answer, Some(404), "{file}");
    }
    assert_eq!(live.get("/twin.html").body, "<p>twin</p>\n");
    assert_eq!(live.get("/twin").body, "twin\n");
    for address in [
        "/UP.RS",
        "/UP",
        "/up",
        "/hello",
        "/HELLO",
        "/readme",
        "/Readme",
        "/SUB/page",
        "/sub/PAGE",
        "/Sub/",
        "/SUB",
        "/sub/PAGE.html",
        "/A/x.txt",
        "/a/X.TXT",
        "/LINKED.txt",
        "/a/SELF/x.txt",
        "/caf%C3%A9.txt",
        "/CAFE%CC%81.txt",
        "/2024/PLAIN.txt",
    ] {
        assert_eq!(live.get(address).status, 404, "{address}");
    }
    assert_eq!(live.get("/Hello").body, "7");
    assert_eq!(live.get("/cafe%CC%81.txt").body, "decomposed\n");
    assert_eq!(live.get("/2024/plain.txt").body, "digits\n");
    assert_eq!(live.get("/a/self/x.txt").body, "x\n");
    assert_eq!(live.get("/sub").status, 301);
    let readme = live.get("/README?x=4");
    assert_eq!(
        (readme.body.as_str(), readme.header("x-rusterpret-hidden")),
        ("8", "README")
    );
    assert_eq!(live.get("/%40at").body, "5");
    let at = Parsed::parse(&live.api("run", "{\"page\":\"/%40at\"}").body);
    assert_eq!(at.get("body").text(), "5");
    let named = Parsed::parse(
        &live
            .api(
                "evaluate",
                "{\"source\":\"pub fn run() -> i32 {\\n    6\\n}\\n\",\"name\":\"@one.rs\"}",
            )
            .body,
    );
    assert_eq!(
        (named.get("status"), named.get("body").text()),
        (&Parsed::Number(String::from("200")), "6")
    );

    let page = "mod part;\n\npub fn run() -> i32 {\n    part::VALUE\n}\n";
    let written = live.api(
        "write",
        &format!(
            "{{\"file\":\"deep/main.rs\",\"content\":{}}}",
            Wire::quoted(page)
        ),
    );
    assert_eq!(written.status, 200, "{}", written.body);
    let missing = Parsed::parse(&live.api("describe", "{\"page\":\"/deep/main\"}").body);
    assert_eq!(missing.get("state").text(), "diagnostic");
    let looked: Vec<(&str, &Parsed)> = missing
        .get("sources")
        .items()
        .iter()
        .map(|source| (source.get("file").text(), source.get("found")))
        .collect();
    assert_eq!(
        looked,
        [
            ("deep/part.rs", &Parsed::Flag(false)),
            ("deep/part/mod.rs", &Parsed::Flag(false)),
        ]
    );
    let part = live.api(
        "write",
        "{\"file\":\"deep/part.rs\",\"content\":\"pub const VALUE: i32 = 9;\\n\"}",
    );
    assert_eq!(part.status, 200, "{}", part.body);
    let ready = Parsed::parse(&live.api("describe", "{\"page\":\"/deep/main\"}").body);
    assert_eq!(ready.get("state").text(), "ready");
    let found: Vec<&str> = ready
        .get("sources")
        .items()
        .iter()
        .filter(|source| source.get("found") == &Parsed::Flag(true))
        .map(|source| source.get("file").text())
        .collect();
    assert_eq!(found, ["deep/part.rs"]);
    for file in found {
        let read = live.api("read", &format!("{{\"file\":\"{file}\"}}"));
        assert_eq!(read.status, 200, "{file}: {}", read.body);
    }

    let held = || {
        Parsed::parse(&live.api("about", "{}").body)
            .get("prepared_pages")
            .clone()
    };
    let count = |number: usize| Parsed::Number(number.to_string());
    let before = match held() {
        Parsed::Number(number) => number.parse::<usize>().expect("a count"),
        other => panic!("not a count: {other:?}"),
    };
    for name in ["one", "two"] {
        let source = "pub fn run() -> i32 {\n    1\n}\n";
        let made = live.api(
            "write",
            &format!(
                "{{\"file\":\"made/{name}.rs\",\"content\":{}}}",
                Wire::quoted(source)
            ),
        );
        assert_eq!(made.status, 200, "{}", made.body);
        assert_eq!(live.get(&format!("/made/{name}")).body, "1");
    }
    assert_eq!(held(), count(before + 2));
    assert_eq!(live.api("remove", "{\"file\":\"made/one.rs\"}").status, 200);
    assert_eq!(held(), count(before + 1));
    fs::remove_file(live.site("made/two.rs")).expect("a file removed by hand");
    assert_eq!(held(), count(before + 1));
    fs::write(
        live.site("made/three.rs"),
        "pub fn run() -> i32 {\n    3\n}\n",
    )
    .expect("a page");
    assert_eq!(live.get("/made/three").body, "3");
    assert_eq!(
        held(),
        count(before + 1),
        "a new page must take the place of the one whose file is gone"
    );

    let alone = Pipe::started(
        "api-pages-alone",
        &[("index.rs", Live::DOUBLED)],
        "index.rs",
        &[],
    );
    let mut alone = alone;
    let pages = Parsed::parse(&alone.ask(&Wire::call(1, "pages", "{}", false)));
    let file = pages
        .get("result")
        .get("structuredContent")
        .get("pages")
        .items()[0]
        .get("file")
        .text()
        .to_owned();
    assert_eq!(file, "index.rs");
    let described =
        Parsed::parse(&alone.ask(&Wire::call(2, "describe", "{\"page\":\"/\"}", false)));
    assert_eq!(
        described
            .get("result")
            .get("structuredContent")
            .get("file")
            .text(),
        file
    );
    let read = Parsed::parse(&alone.ask(&Wire::call(
        3,
        "read",
        &format!("{{\"file\":\"{file}\"}}"),
        false,
    )));
    assert_eq!(
        read.get("result")
            .get("structuredContent")
            .get("content")
            .text(),
        Live::DOUBLED
    );
}

#[test]
fn mcp_over_http_agrees_with_stdio_and_with_the_api() {
    let files = [
        ("index.rs", Live::DOUBLED),
        ("text.rs", Live::COLLECTIONS),
        ("about.html", "<p>about</p>\n"),
        ("vorgang.rs", Live::VORGANG),
    ];
    let live = Live::interface("mcp-http", &files);
    let mut pipe = Pipe::open("mcp-http-pipe", &files);
    let named = |method: &'static str, name: &'static str| {
        [Wire::VERSION, ("Mcp-Method", method), ("Mcp-Name", name)]
    };
    let mut id = 0;
    for (tool, arguments) in [
        ("pages", "{}"),
        ("describe", "{\"page\":\"/\"}"),
        ("run", "{\"page\":\"/\",\"arguments\":{\"x\":21}}"),
        ("run", "{\"page\":\"/text\",\"arguments\":{\"x\":39}}"),
        ("run", "{\"page\":\"/\",\"arguments\":{\"x\":1073741824}}"),
        ("run", "{\"page\":\"/\"}"),
        ("get", "{\"address\":\"/about\"}"),
        ("get", "{\"address\":\"/missing\"}"),
        ("read", "{\"file\":\"index.rs\"}"),
        (
            "write",
            "{\"file\":\"made.rs\",\"content\":\"pub fn run() -> i32 {\\n    5\\n}\\n\"}",
        ),
        ("run", "{\"page\":\"/made\"}"),
        ("remove", "{\"file\":\"made.rs\"}"),
        ("read", "{\"file\":\"made.rs\"}"),
        ("run", "{\"page\":7}"),
        ("describe", "{\"page\":\"/vorgang\"}"),
        ("run", "{\"page\":\"/vorgang\",\"form\":{\"id\":\"A-101\"}}"),
        ("run", "{\"page\":\"/vorgang\",\"form\":{\"id\":\"B 7&=\"}}"),
        ("run", "{\"page\":\"/vorgang\",\"form\":{}}"),
        ("run", "{\"page\":\"/\",\"form\":{\"x\":3}}"),
        ("run", "{\"page\":\"/about\",\"form\":{\"x\":3}}"),
        ("run", "{\"page\":\"/missing\",\"form\":{}}"),
        (
            "run",
            "{\"page\":\"/vorgang\",\"arguments\":{\"erledigt\":\"A-101\"},\"form\":{\"id\":\"A-101\"}}",
        ),
        ("run", "{\"page\":\"/vorgang\",\"form\":\"id=A-101\"}"),
        ("run", "{\"page\":\"/.rusterpret/api/about\",\"form\":{}}"),
    ] {
        id += 1;
        let modern = live.mcp(
            &named("tools/call", tool),
            &Wire::call(id, tool, arguments, true),
        );
        assert_eq!(modern.status, 200, "{tool} {arguments}: {}", modern.body);
        assert_eq!(modern.header("content-type"), "application/json");
        let legacy = pipe.ask(&Wire::call(id, tool, arguments, false));
        let (over_http, over_stdio) = (&Wire::returned(&modern.body), &Wire::returned(&legacy));
        assert_eq!(
            Wire::steady(over_http),
            Wire::steady(over_stdio),
            "{tool} {arguments}"
        );
        assert_eq!(
            modern.body.contains(",\"isError\":true"),
            legacy.contains(",\"isError\":true"),
            "{tool} {arguments}"
        );
        if tool == "write" || tool == "remove" {
            continue;
        }
        let direct = live.api(tool, arguments);
        assert_eq!(
            Wire::steady(over_http).replace("\"fresh\"", "\"reused\""),
            Wire::steady(&direct.body).replace("\"fresh\"", "\"reused\""),
            "{tool} {arguments}"
        );
        assert_eq!(
            modern.body.contains(",\"isError\":true"),
            direct.status != 200,
            "{tool} {arguments}: {} and {}",
            modern.body,
            direct.body
        );
    }
    let about = live.mcp(
        &named("tools/call", "about"),
        &Wire::call(1, "about", "{}", true),
    );
    assert_eq!(Wire::returned(&about.body), live.api("about", "{}").body);
    let discover = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"server/discover\",\"params\":{{{}}}}}",
        Wire::META
    );
    let listing = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{{{}}}}}",
        Wire::META
    );
    let run = Wire::call(1, "run", "{\"page\":\"/\",\"arguments\":{\"x\":2}}", true);
    let old = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}";
    let lost = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"nothing/here\",\"params\":{{{}}}}}",
        Wire::META
    );
    let stray = Wire::call(1, "nothing", "{}", true);
    let bare = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2026-07-28\"}}}".to_owned();
    let future = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2031-01-01\",\"io.modelcontextprotocol/clientCapabilities\":{}}}}".to_owned();
    let mismatch = |header: &str, sent: &str, body: &str| {
        format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{{\"code\":-32020,\"message\":\"Header mismatch: {header} header value '{sent}' does not match body value '{body}'\"}}}}"
        )
    };
    for (headers, message, status, expected) in [
        (
            &[Wire::VERSION, ("Mcp-Method", "server/discover")][..],
            discover.as_str(),
            200,
            String::from("\"supportedVersions\":[\"2026-07-28\"]"),
        ),
        (
            &[Wire::VERSION, ("Mcp-Method", "tools/list")],
            listing.as_str(),
            200,
            String::from("\"resultType\":\"complete\",\"tools\":["),
        ),
        (
            &[
                Wire::VERSION,
                ("mcp-method", "tools/call"),
                ("MCP-NAME", "run"),
            ],
            run.as_str(),
            200,
            String::from("\\\"body\\\":\\\"4\\\""),
        ),
        (
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", "=?base64?cnVu?="),
            ],
            run.as_str(),
            200,
            String::from("\\\"body\\\":\\\"4\\\""),
        ),
        (
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", "read"),
            ],
            run.as_str(),
            400,
            mismatch("Mcp-Name", "read", "run"),
        ),
        (
            &[Wire::VERSION, ("Mcp-Method", "tools/call")],
            run.as_str(),
            400,
            mismatch("Mcp-Name", "", "run"),
        ),
        (
            &[Wire::VERSION, ("Mcp-Method", "tools/list")],
            run.as_str(),
            400,
            mismatch("Mcp-Method", "tools/list", "tools/call"),
        ),
        (
            &[Wire::VERSION],
            listing.as_str(),
            400,
            mismatch("Mcp-Method", "", "tools/list"),
        ),
        (
            &[("Mcp-Method", "tools/list")],
            listing.as_str(),
            400,
            mismatch("MCP-Protocol-Version", "", "2026-07-28"),
        ),
        (
            &[
                ("MCP-Protocol-Version", "2025-11-25"),
                ("Mcp-Method", "tools/list"),
            ],
            listing.as_str(),
            400,
            mismatch("MCP-Protocol-Version", "2025-11-25", "2026-07-28"),
        ),
        (
            &[Wire::VERSION, ("Mcp-Method", "tools/list")],
            old,
            400,
            mismatch("MCP-Protocol-Version", "2026-07-28", ""),
        ),
        (
            &[Wire::VERSION, Wire::VERSION, ("Mcp-Method", "tools/list")],
            listing.as_str(),
            400,
            mismatch("MCP-Protocol-Version", "", "2026-07-28"),
        ),
        (
            &[],
            old,
            200,
            String::from("{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":["),
        ),
        (
            &[("MCP-Protocol-Version", "2025-06-18")],
            old,
            200,
            String::from("{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":["),
        ),
        (
            &[("MCP-Protocol-Version", "2031-01-01")],
            old,
            400,
            String::from("\"code\":-32600"),
        ),
        (
            &[],
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"test\",\"version\":\"1\"}}}",
            200,
            String::from("\"result\":{\"protocolVersion\":\"2025-11-25\""),
        ),
        (
            &[],
            "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}",
            202,
            String::new(),
        ),
        (
            &[],
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}",
            202,
            String::new(),
        ),
        (
            &[],
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"nothing/here\"}",
            200,
            String::from("\"code\":-32601"),
        ),
        (
            &[Wire::VERSION, ("Mcp-Method", "nothing/here")],
            lost.as_str(),
            404,
            String::from("\"code\":-32601"),
        ),
        (
            &[],
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"nothing\"}}",
            200,
            String::from("\"code\":-32602,\"message\":\"Unknown tool: nothing\""),
        ),
        (
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", "nothing"),
            ],
            stray.as_str(),
            200,
            String::from("\"code\":-32602,\"message\":\"Unknown tool: nothing\""),
        ),
        (
            &[Wire::VERSION, ("Mcp-Method", "tools/list")],
            bare.as_str(),
            400,
            String::from(
                "\"code\":-32602,\"message\":\"Invalid params: `_meta` needs `io.modelcontextprotocol/clientCapabilities`\"",
            ),
        ),
        (
            &[
                ("MCP-Protocol-Version", "2031-01-01"),
                ("Mcp-Method", "tools/list"),
            ],
            future.as_str(),
            400,
            String::from(
                "\"code\":-32022,\"message\":\"Unsupported protocol version\",\"data\":{\"supported\":[\"2026-07-28\"],\"requested\":\"2031-01-01\"}",
            ),
        ),
        (
            &[],
            "{\"jsonrpc\":\"2.0\",\"id\":1,",
            400,
            String::from(
                "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}",
            ),
        ),
        (&[], "[]", 400, String::from("\"code\":-32600")),
    ] {
        let reply = live.mcp(headers, message);
        assert_eq!(
            reply.status, status,
            "{headers:?} {message}: {}",
            reply.body
        );
        assert!(
            reply.body.contains(&expected) && (status != 202 || reply.body.is_empty()),
            "{headers:?} {message}: {}",
            reply.body
        );
    }
    let token = format!("Bearer {}", Live::TOKEN);
    let asked = live.send(
        format!(
            "GET /.rusterpret/mcp HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!((asked.status, asked.header("allow")), (405, "POST"));
    let open = live.post(
        "/.rusterpret/mcp",
        &[
            ("Host", &live.address),
            ("Content-Type", "application/json"),
        ],
        old.as_bytes(),
    );
    assert_eq!(open.status, 401, "{}", open.body);
    let foreign = live.mcp(&[("Origin", "http://example.com")], old);
    assert_eq!(foreign.status, 403, "{}", foreign.body);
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
        let between: Vec<&str> = text.split('@').collect();
        let marked = between.iter().skip(1).rev().skip(1).any(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|letter| letter.is_ascii_uppercase() || letter == '_')
        });
        assert!(!marked, "{path}: a placeholder was left in the text");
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

struct Listing;

impl Listing {
    const NAME: &'static str = concat!("io.github.LEVOGNE/", env!("CARGO_PKG_NAME"));
    const PLUGIN: &'static str = "claude-plugin";

    fn named(readme: &str) -> bool {
        let token = format!("mcp-name: {}", Self::NAME);
        readme.match_indices(&token).any(|(at, _)| {
            !readme[at + token.len()..]
                .starts_with(|next: char| next.is_ascii_alphanumeric() || "._/-".contains(next))
        })
    }

    fn entered(folder: Option<&Path>) -> Vec<String> {
        let entry = Parsed::file("server.json");
        let [package] = entry.get("packages").items() else {
            panic!("server.json lists one package");
        };
        assert!(
            package.find("runtimeHint").is_none(),
            "the entry names no program that would start the server"
        );
        let [verb, site, port] = package.get("packageArguments").items() else {
            panic!("server.json gives the program three arguments");
        };
        assert_eq!(
            (verb.get("type").text(), verb.get("value").text()),
            ("positional", "mcp")
        );
        assert_eq!(
            (site.get("type").text(), site.get("valueHint").text()),
            ("positional", "site_folder")
        );
        assert_eq!(site.get("isRequired"), &Parsed::Flag(true));
        assert!(site.find("value").is_none());
        assert_eq!(
            (
                port.get("type").text(),
                port.get("name").text(),
                port.get("value").text()
            ),
            ("named", "--port", "0")
        );
        let (name, value) = (port.get("name").text(), port.get("value").text());
        let fixed = verb.get("value").text().to_owned();
        let default = site.get("default").text();
        assert_eq!(default, ".");
        match folder {
            Some(folder) => vec![
                fixed,
                folder.display().to_string(),
                name.to_owned(),
                value.to_owned(),
            ],
            None => vec![fixed, default.to_owned(), format!("{name}={value}")],
        }
    }

    fn bundled(site: &Path) -> Vec<String> {
        let servers = Parsed::file(&format!("{}/.mcp.json", Self::PLUGIN));
        let server = servers.get("mcpServers").get(env!("CARGO_PKG_NAME"));
        assert_eq!(server.get("command").text(), env!("CARGO_PKG_NAME"));
        server
            .get("args")
            .items()
            .iter()
            .map(|argument| {
                argument
                    .text()
                    .replace("${CLAUDE_PROJECT_DIR}", &site.display().to_string())
            })
            .collect()
    }

    fn serves(name: &str, inside: bool, arguments: impl FnOnce(&Path) -> Vec<String>) {
        let mut pipe = Pipe::argued(name, inside, arguments);
        let started = pipe.ask(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
        );
        assert!(started.contains("\"serverInfo\""), "{name}: {started}");
        let call = |pipe: &mut Pipe, tool: &str, arguments: &str| {
            let reply = Parsed::parse(&pipe.ask(&format!(
                r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"{tool}","arguments":{arguments}}}}}"#
            )));
            reply.get("result").get("structuredContent").clone()
        };
        let about = call(&mut pipe, "about", "{}");
        let served = fs::canonicalize(&pipe.site).expect("the folder of the site");
        assert_eq!(
            about.get("serving").text(),
            served.display().to_string(),
            "{name}"
        );
        let address = about
            .get("address")
            .text()
            .strip_prefix("http://")
            .and_then(|rest| rest.strip_suffix('/'))
            .unwrap_or_else(|| panic!("{name}: no address in {about:?}"))
            .to_owned();
        assert!(
            address.starts_with("127.0.0.1:") && !address.ends_with(":0"),
            "{name}: {address}"
        );
        let written = call(
            &mut pipe,
            "write",
            &format!(
                r#"{{"file":"index.rs","content":{}}}"#,
                Wire::quoted(Live::DOUBLED)
            ),
        );
        assert_eq!(written.get("created"), &Parsed::Flag(true), "{name}");
        let seen = Live::exchange(
            &address,
            format!("GET /?x=21 HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        );
        assert_eq!(
            (seen.status, seen.body.as_str()),
            (200, doubled::run(21).to_string().as_str()),
            "{name}"
        );
    }
}

#[test]
fn registry_entry_and_plugin_stay_in_step() {
    let version = env!("CARGO_PKG_VERSION");
    let package = env!("CARGO_PKG_NAME");
    let repository = env!("CARGO_PKG_REPOSITORY");
    let entry = Parsed::file("server.json");
    assert_eq!(entry.get("name").text(), Listing::NAME);
    assert_eq!(entry.get("version").text(), version);
    assert_eq!(entry.get("repository").get("url").text(), repository);
    assert!(entry.get("description").text().chars().count() <= 100);
    let [listed] = entry.get("packages").items() else {
        panic!("server.json lists one package");
    };
    assert_eq!(listed.get("registryType").text(), "cargo");
    assert_eq!(listed.get("registryBaseUrl").text(), "https://crates.io");
    assert_eq!(listed.get("identifier").text(), package);
    assert_eq!(listed.get("version").text(), version);
    assert_eq!(listed.get("transport").get("type").text(), "stdio");
    for path in ["README.md"]
        .into_iter()
        .map(String::from)
        .chain(Document::LANGUAGES.map(|language| format!("docs/{language}/README.md")))
    {
        assert!(
            Listing::named(&Document::read(&path).0),
            "{path}: no line `mcp-name: {}` that ends after the name",
            Listing::NAME
        );
    }
    assert!(!Listing::named(&format!("mcp-name: {}.", Listing::NAME)));
    assert!(!Listing::named(&format!("mcp-name: {}-pro", Listing::NAME)));
    assert!(Listing::named(&format!("`mcp-name: {}`", Listing::NAME)));

    let plugin = Parsed::file(&format!("{}/.claude-plugin/plugin.json", Listing::PLUGIN));
    assert_eq!(plugin.get("name").text(), package);
    assert_eq!(plugin.get("version").text(), version);
    assert_eq!(plugin.get("repository").text(), repository);
    assert_eq!(plugin.get("license").text(), env!("CARGO_PKG_LICENSE"));
    let market = Parsed::file(".claude-plugin/marketplace.json");
    let [offered] = market.get("plugins").items() else {
        panic!("the marketplace lists one plugin");
    };
    assert_eq!(offered.get("name").text(), package);
    assert_eq!(
        offered.get("source").text(),
        format!("./{}", Listing::PLUGIN)
    );
    assert!(offered.find("version").is_none());
    let guide = Document::read(&format!("{}/README.md", Listing::PLUGIN));
    let mut fenced = false;
    let words = guide
        .0
        .lines()
        .filter(|line| {
            let fence = line.trim_start().starts_with("```");
            fenced ^= fence;
            !fenced && !fence
        })
        .flat_map(str::split_whitespace)
        .count();
    assert!(words >= 40, "the README of the plugin has {words} words");
    assert!(guide.0.contains(&format!(
        "claude plugin install {package}@{}",
        market.get("name").text()
    )));

    Listing::serves("listing-registry", false, |site| {
        Listing::entered(Some(site))
    });
    Listing::serves("listing-registry-default", true, |_| Listing::entered(None));
    Listing::serves("listing-plugin", false, Listing::bundled);
}

#[test]
fn an_option_and_its_value_may_be_one_argument() {
    let mut pipe = Pipe::started(
        "joined-option",
        &[("kept=whole/index.rs", Live::DOUBLED)],
        "kept=whole",
        &["--analysis-limit=30", "--port=0", "--host=first=second"],
    );
    let about = Effects::answered(&mut pipe, "about", "{}");
    assert!(
        about.get("serving").text().ends_with("/kept=whole"),
        "{about:?}"
    );
    let address = about
        .get("address")
        .text()
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.strip_suffix('/'))
        .filter(|port| *port != "0")
        .map(|port| format!("127.0.0.1:{port}"))
        .unwrap_or_else(|| panic!("no address in {about:?}"));
    let named = Effects::fetched(&address, Some("first=second"), "/?x=21");
    assert_eq!(
        (named.status, named.body.as_str()),
        (200, doubled::run(21).to_string().as_str())
    );
    assert_eq!(
        Effects::fetched(&address, Some("first"), "/?x=21").status,
        403
    );
    let booth = Booth::start("joined-playground", &["--sessions=1"]);
    booth.open();
    assert_eq!(booth.post(Booth::OPEN, "", "").status, 503);
    for arguments in [
        ["serve", "x.rs", "--api=true"],
        ["serve", "x.rs", "--analysis-limit=0"],
        ["serve", "x.rs", "--port="],
        ["mcp", "x.rs", "--port=0=0"],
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
}

struct Effects;

impl Effects {
    const READING: [&'static str; 5] = ["about", "pages", "describe", "read", "log"];
    const RUNNING: [&'static str; 3] = ["run", "get", "evaluate"];
    const WRITER: &'static str = "pub fn run() -> String {\n    std::fs::write(\"made.txt\", \"made by a page\").unwrap();\n    std::fs::remove_file(\"old.txt\").unwrap();\n    String::from(\"done\")\n}\n";
    const NETWORK: &'static str = "use std::net::{TcpStream, ToSocketAddrs, UdpSocket};\n\npub fn run(way: i32) -> String {\n    let reached = match way {\n        0 => TcpStream::connect(\"127.0.0.1:9\").is_ok(),\n        1 => UdpSocket::bind(\"127.0.0.1:0\").is_ok(),\n        _ => \"localhost:80\".to_socket_addrs().is_ok(),\n    };\n    reached.to_string()\n}\n";

    fn hinted(tools: &[Parsed], way: &str) {
        let names: Vec<&str> = tools.iter().map(|tool| tool.get("name").text()).collect();
        assert_eq!(names, Wire::NAMES, "{way}");
        for tool in tools {
            let name = tool.get("name").text();
            let hints = tool.get("annotations");
            let reads = Self::READING.contains(&name);
            assert_eq!(
                hints.get("readOnlyHint"),
                &Parsed::Flag(reads),
                "{way} {name}"
            );
            assert_eq!(
                hints.get("destructiveHint"),
                &Parsed::Flag(!reads),
                "{way} {name}"
            );
            assert_eq!(
                hints.get("openWorldHint"),
                &Parsed::Flag(false),
                "{way} {name}"
            );
        }
    }

    fn answered(pipe: &mut Pipe, tool: &str, arguments: &str) -> Parsed {
        let reply = Parsed::parse(&pipe.ask(&format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"{tool}","arguments":{arguments}}}}}"#
        )));
        reply.get("result").get("structuredContent").clone()
    }

    fn fetched(address: &str, host: Option<&str>, path: &str) -> Reply {
        let host = host.map_or(String::new(), |host| format!("Host: {host}\r\n"));
        Live::exchange(
            address,
            format!("GET {path} HTTP/1.1\r\n{host}Connection: close\r\n\r\n").as_bytes(),
        )
    }
}

#[test]
fn tools_say_that_running_a_page_can_change_files() {
    let mut pipe = Pipe::open(
        "effects-stdio",
        &[
            ("writer.rs", Effects::WRITER),
            ("network.rs", Effects::NETWORK),
            ("old.txt", "old\n"),
        ],
    );
    let listed = Parsed::parse(&pipe.ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#));
    Effects::hinted(listed.get("result").get("tools").items(), "stdio");
    let done = Effects::answered(&mut pipe, "get", r#"{"address":"/writer"}"#);
    assert_eq!(done.get("status"), &Parsed::Number(String::from("200")));
    assert_eq!(done.get("body").text(), "done");
    assert_eq!(
        fs::read_to_string(pipe.site.join("made.txt")).expect("the file the page made"),
        "made by a page"
    );
    assert!(!pipe.site.join("old.txt").exists());
    for (way, call) in [(0, "socket"), (1, "socket"), (2, "getaddrinfo")] {
        let refused = Effects::answered(
            &mut pipe,
            "get",
            &format!(r#"{{"address":"/network?way={way}"}}"#),
        );
        let body = refused.get("body").text();
        assert_eq!(
            refused.get("status"),
            &Parsed::Number(String::from("501")),
            "{way}: {body}"
        );
        assert!(
            body.contains(call) && body.contains("not supported"),
            "{way}: {body}"
        );
    }

    let live = Live::interface("effects-http", &[("index.rs", Live::DOUBLED)]);
    let listing = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{{{}}}}}",
        Wire::META
    );
    let listed = live.mcp(&[Wire::VERSION, ("Mcp-Method", "tools/list")], &listing);
    assert_eq!(listed.status, 200, "{}", listed.body);
    Effects::hinted(
        Parsed::parse(&listed.body)
            .get("result")
            .get("tools")
            .items(),
        "http",
    );
    let index = live.send(
        format!(
            "GET /.rusterpret/api HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
            live.address,
            Live::TOKEN
        )
        .as_bytes(),
    );
    assert_eq!(index.status, 200, "{}", index.body);
    let index = Parsed::parse(&index.body);
    let operations = index.get("operations").items();
    assert_eq!(operations.len(), Wire::NAMES.len());
    for operation in operations {
        let name = operation.get("name").text();
        let runs = Effects::RUNNING.contains(&name);
        let changes = !runs && !Effects::READING.contains(&name);
        assert_eq!(operation.get("runs_pages"), &Parsed::Flag(runs), "{name}");
        assert_eq!(
            operation.get("changes_files"),
            &Parsed::Flag(changes),
            "{name}"
        );
    }
}

#[test]
fn a_server_with_the_interface_answers_only_its_own_names() {
    let files = [("notes.txt", "notes\n"), ("index.rs", Live::DOUBLED)];
    let mut pipe = Pipe::started(
        "names-mcp",
        &files,
        "",
        &["--port", "0", "--host", "play.test"],
    );
    let about = Effects::answered(&mut pipe, "about", "{}");
    let address = about
        .get("address")
        .text()
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned();
    let port = address.rsplit(':').next().expect("a port").to_owned();
    let local = format!("localhost:{port}");
    let foreign = format!("rebound.example:{port}");
    for (host, status) in [
        (Some(address.as_str()), 200),
        (Some(local.as_str()), 200),
        (Some("play.test"), 200),
        (Some("rebound.example"), 403),
        (Some(foreign.as_str()), 403),
        (Some("play.test:1"), 403),
        (None, 403),
    ] {
        let file = Effects::fetched(&address, host, "/notes.txt");
        assert_eq!(file.status, status, "{host:?}: {}", file.body);
        let page = Effects::fetched(&address, host, "/?x=21");
        assert_eq!(page.status, status, "{host:?}: {}", page.body);
        match status {
            200 => {
                assert_eq!(file.body, "notes\n");
                assert_eq!(page.body, doubled::run(21).to_string());
            }
            _ => {
                assert!(!file.body.contains("notes"), "{host:?}: {}", file.body);
                assert!(file.body.contains("--host"), "{host:?}: {}", file.body);
            }
        }
    }
    let told = Effects::fetched(&address, Some("rebound.example"), "/notes.txt");
    assert!(
        told.body.contains("start it with --host rebound.example."),
        "{}",
        told.body
    );
    let inside = Effects::answered(&mut pipe, "get", r#"{"address":"/notes.txt"}"#);
    assert_eq!(inside.get("status"), &Parsed::Number(String::from("200")));
    let logged = Effects::answered(&mut pipe, "log", "{}");
    assert!(
        format!("{logged:?}").contains("GET /notes.txt -> 403 Forbidden"),
        "{logged:?}"
    );

    let live = Live::interface("names-api", &files);
    let refused = Effects::fetched(&live.address, Some("rebound.example"), "/notes.txt");
    assert_eq!(refused.status, 403, "{}", refused.body);
    assert_eq!(
        Effects::fetched(&live.address, Some(&live.address), "/notes.txt").status,
        200
    );
    let token = format!("Bearer {}", Live::TOKEN);
    let interface = live.send(
        format!(
            "GET /.rusterpret/api/about HTTP/1.1\r\nHost: rebound.example\r\nAuthorization: {token}\r\nConnection: close\r\n\r\n"
        )
        .as_bytes(),
    );
    assert_eq!(interface.status, 403, "{}", interface.body);
    assert!(
        interface.body.contains("\"kind\":\"denied\""),
        "{}",
        interface.body
    );

    let plain = Live::folder("names-serve", &files);
    let open = Effects::fetched(&plain.address, Some("rebound.example"), "/notes.txt");
    assert_eq!((open.status, open.body.as_str()), (200, "notes\n"));
}

struct Section;

impl Section {
    const HEADING: &'static str = "## Use with Codex or Claude Code";
    const CODEX: &'static str = r#"$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'"#;
    const CLAUDE: &'static str = r#"$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'"#;
    const FIXED: &'static str = include_str!("programs/total.rs");

    fn started(line: &str) -> (String, Vec<String>) {
        let strings = |list: &Parsed| {
            list.items()
                .iter()
                .map(|item| item.text().to_owned())
                .collect::<Vec<_>>()
        };
        if let Some(rest) = line.strip_prefix("$ claude --mcp-config '") {
            let config = Parsed::parse(rest.strip_suffix('\'').expect("a quoted configuration"));
            let server = config.get("mcpServers").get("rusterpret");
            return (
                server.get("command").text().to_owned(),
                strings(server.get("args")),
            );
        }
        let rest = line
            .strip_prefix("$ codex -c 'mcp_servers.rusterpret={")
            .and_then(|rest| rest.strip_suffix("}'"))
            .unwrap_or_else(|| panic!("not a command of the section: {line}"));
        let (command, arguments) = rest.split_once(",args=").expect("args");
        let command = command
            .strip_prefix("command=")
            .map(|quoted| Parsed::parse(quoted).text().to_owned())
            .expect("command");
        (command, strings(&Parsed::parse(arguments)))
    }

    fn printed(path: &str) -> Vec<String> {
        Document::read(path)
            .0
            .lines()
            .filter(|line| {
                line.starts_with("$ codex -c ") || line.starts_with("$ claude --mcp-config ")
            })
            .map(str::to_owned)
            .collect()
    }
    const CORRECT: &'static str = "6 * 7";
    const WRONG: &'static str = "\"42\"";

    fn broken() -> String {
        assert_eq!(Self::FIXED.matches(Self::CORRECT).count(), 1);
        Self::FIXED.replace(Self::CORRECT, Self::WRONG)
    }

    fn diagnosed(status: u16, body: &str, way: &str) {
        assert_eq!(status, 500, "{way}: {body}");
        for part in [
            "error[E0308]: mismatched types",
            "index.rs:2:22",
            "expected `i32`, found `&str`",
        ] {
            assert!(body.contains(part), "{way}: no {part} in {body}");
        }
    }

    fn shown(status: u16, body: &str, way: &str) {
        assert_eq!((status, body), (200, total::run().as_str()), "{way}");
    }

    fn browsed(address: &str) -> Reply {
        Effects::fetched(address, Some(address), "/")
    }

    fn answer(result: &Parsed) -> (u16, String) {
        let status = match result.get("status") {
            Parsed::Number(number) => number.parse().expect("a status"),
            other => panic!("no status: {other:?}"),
        };
        (status, result.get("body").text().to_owned())
    }

    fn written(source: &str) -> String {
        format!(
            r#"{{"file":"index.rs","content":{}}}"#,
            Wire::quoted(source)
        )
    }
}

#[test]
fn the_commands_of_the_section_start_the_server_on_a_free_port() {
    let codex = Section::started(Section::CODEX);
    let claude = Section::started(Section::CLAUDE);
    assert_eq!(codex, claude);
    assert_eq!(codex.0, env!("CARGO_PKG_NAME"));
    assert_eq!(codex.1, ["mcp", ".", "--port", "0"]);

    let shown = Section::printed("README.md");
    for language in Document::LANGUAGES {
        let path = format!("docs/{language}/README.md");
        assert_eq!(Section::printed(&path), shown, "{path}");
    }
    let expected = match Document::read("README.md").0.contains(Section::HEADING) {
        true => vec![Section::CODEX.to_owned(), Section::CLAUDE.to_owned()],
        false => Vec::new(),
    };
    assert_eq!(shown, expected, "the commands the README prints");

    let mut pipe = Pipe::argued("section-commands", false, |site| {
        codex
            .1
            .iter()
            .map(|argument| match argument.as_str() {
                "." => site.display().to_string(),
                other => other.to_owned(),
            })
            .collect()
    });
    let about = Effects::answered(&mut pipe, "about", "{}");
    let address = about
        .get("address")
        .text()
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned();
    let port: u16 = address
        .strip_prefix("127.0.0.1:")
        .and_then(|port| port.parse().ok())
        .unwrap_or_else(|| panic!("an address on 127.0.0.1: {address}"));
    assert_ne!(port, 0);
    Effects::answered(&mut pipe, "write", &Section::written(Section::FIXED));
    let seen = Section::browsed(&address);
    Section::shown(seen.status, &seen.body, "the commands of the section");
    let other = Effects::fetched(&address, Some("rebound.example"), "/");
    assert_eq!(other.status, 403, "{}", other.body);
    assert!(
        other.body.starts_with(&format!(
            "While its interface for programs is on, this server answers only requests addressed to {address} or localhost:{port}"
        )),
        "{}",
        other.body
    );
}

#[test]
fn the_steps_of_the_section_for_assistants_run_through_every_way() {
    let broken = Section::broken();
    let get = r#"{"address":"/"}"#;

    let mut pipe = Pipe::argued("section-stdio", false, |site| {
        let site = site.display().to_string();
        ["mcp", &site, "--port", "0"].map(String::from).to_vec()
    });
    let about = Effects::answered(&mut pipe, "about", "{}");
    let address = about
        .get("address")
        .text()
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned();
    let missing = Section::answer(&Effects::answered(&mut pipe, "get", get));
    assert_eq!(missing.0, 404, "{}", missing.1);
    let created = Effects::answered(&mut pipe, "write", &Section::written(&broken));
    assert_eq!(created.get("created"), &Parsed::Flag(true));
    let (status, body) = Section::answer(&Effects::answered(&mut pipe, "get", get));
    Section::diagnosed(status, &body, "stdio");
    let seen = Section::browsed(&address);
    Section::diagnosed(seen.status, &seen.body, "stdio, browser");
    let replaced = Effects::answered(&mut pipe, "write", &Section::written(Section::FIXED));
    assert_eq!(replaced.get("created"), &Parsed::Flag(false));
    let (status, body) = Section::answer(&Effects::answered(&mut pipe, "get", get));
    Section::shown(status, &body, "stdio");
    let seen = Section::browsed(&address);
    Section::shown(seen.status, &seen.body, "stdio, browser");

    let live = Live::interface("section-http", &[("about.html", "<p>about</p>\n")]);
    let called = |tool: &'static str, arguments: &str| {
        let reply = live.mcp(
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", tool),
            ],
            &Wire::call(1, tool, arguments, true),
        );
        assert_eq!(reply.status, 200, "{tool}: {}", reply.body);
        Parsed::parse(&Wire::returned(&reply.body))
    };
    called("write", &Section::written(&broken));
    let (status, body) = Section::answer(&called("get", get));
    Section::diagnosed(status, &body, "mcp over http");
    called("write", &Section::written(Section::FIXED));
    let (status, body) = Section::answer(&called("get", get));
    Section::shown(status, &body, "mcp over http");

    let live = Live::interface("section-api", &[("about.html", "<p>about</p>\n")]);
    let operated = |operation: &str, arguments: &str| {
        let reply = live.api(operation, arguments);
        assert_eq!(reply.status, 200, "{operation}: {}", reply.body);
        Parsed::parse(&reply.body)
    };
    operated("write", &Section::written(&broken));
    let (status, body) = Section::answer(&operated("get", get));
    Section::diagnosed(status, &body, "api");
    let seen = Section::browsed(&live.address);
    Section::diagnosed(seen.status, &seen.body, "api, browser");
    operated("write", &Section::written(Section::FIXED));
    let (status, body) = Section::answer(&operated("get", get));
    Section::shown(status, &body, "api");
    let seen = Section::browsed(&live.address);
    Section::shown(seen.status, &seen.body, "api, browser");
}

struct Visitor {
    token: String,
    mount: String,
}

struct Booth {
    live: Live,
    door: String,
    home: PathBuf,
}

impl Booth {
    const SEED: &'static str = include_str!("../examples/playground/index.rs");
    const PREFIX: &'static str = "/.rusterpret/preview/";
    const OPEN: &'static str = "/.rusterpret/playground/session";
    const RESET: &'static str = "/.rusterpret/playground/reset";
    const PAGES: &'static str = "/.rusterpret/api/pages";
    const LABEL: &'static str = "const KNOPF: &str = \"Erledigt\";";
    const RENAMED: &'static str = "const KNOPF: &str = \"Abhaken\";";
    const ROOT: &'static str = "{\"page\":\"/\"}";

    fn start(name: &str, options: &[&str]) -> Booth {
        let directory = Live::directory(name);
        let mut command = Live::server();
        command
            .arg("playground")
            .args(["--port", "0"])
            .args(options)
            .env("TMPDIR", &directory);
        let file = directory.join("index.rs");
        let live = Live::launch(command, directory, file);
        let announced = live.logged("previews at");
        let door = match announced.split_once("previews at http://") {
            Some((_, rest)) => rest.split('/').next().expect("address").to_owned(),
            None => live.address.clone(),
        };
        let port = live.address.rsplit(':').next().expect("port");
        let home = live.directory.join(format!("rusterpret-playground-{port}"));
        Booth { live, door, home }
    }

    fn post(&self, path: &str, token: &str, body: &str) -> Reply {
        let bearer = format!("Bearer {token}");
        let mut headers = vec![
            ("Host", self.live.address.as_str()),
            ("Content-Type", "application/json"),
        ];
        if !token.is_empty() {
            headers.push(("Authorization", &bearer));
        }
        self.live.post(path, &headers, body.as_bytes())
    }

    fn seated(reply: &Reply) -> Visitor {
        assert_eq!(reply.status, 200, "{}", reply.body);
        let answer = Parsed::parse(&reply.body);
        let preview = answer.get("preview").text();
        let start = preview
            .find(&Self::PREFIX[1..])
            .expect("the address of a preview");
        Visitor {
            token: answer.get("session").text().to_owned(),
            mount: format!("/{}", preview[start..].trim_end_matches('/')),
        }
    }

    fn open(&self) -> Visitor {
        Self::seated(&self.post(Self::OPEN, "", ""))
    }

    fn reset(&self, visitor: &Visitor) -> Visitor {
        Self::seated(&self.post(Self::RESET, &visitor.token, ""))
    }

    fn api(&self, visitor: &Visitor, operation: &str, arguments: &str) -> Parsed {
        let path = format!("/.rusterpret/api/{operation}");
        let reply = self.post(&path, &visitor.token, arguments);
        assert_eq!(reply.status, 200, "{operation}: {}", reply.body);
        Parsed::parse(&reply.body)
    }

    fn write(&self, visitor: &Visitor, source: &str) {
        let arguments = format!(
            "{{\"file\":\"index.rs\",\"content\":{}}}",
            Wire::quoted(source)
        );
        self.api(visitor, "write", &arguments);
    }

    fn asked(&self, method: &str, path: &str, headers: &str, body: &str) -> Reply {
        let raw = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n{headers}Content-Length: {}\r\n\r\n{body}",
            self.door,
            body.len()
        );
        Live::exchange(&self.door, raw.as_bytes())
    }

    fn show(&self, visitor: &Visitor, address: &str) -> Reply {
        self.asked("GET", &format!("{}{address}", visitor.mount), "", "")
    }

    fn press(&self, visitor: &Visitor, address: &str, form: &str) -> Reply {
        let headers = format!("Origin: null\r\nContent-Type: {}\r\n", Live::FORM_TYPE);
        self.asked(
            "POST",
            &format!("{}{address}", visitor.mount),
            &headers,
            form,
        )
    }

    fn sessions(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.home)
            .expect("the folder of the sessions")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn ports(&self) -> (&str, &str) {
        let app = self.live.address.rsplit(':').next().expect("port");
        (app, self.door.rsplit(':').next().expect("port"))
    }

    fn stand(name: &str) -> (PathBuf, [PathBuf; 4]) {
        let stand = Live::directory(name);
        let parts = ["machine.sh", "told", "kernel", "image"].map(|part| stand.join(part));
        let [program, told, kernel, image] = &parts;
        let made = Command::new("mkfifo")
            .arg(told)
            .status()
            .expect("mkfifo must run");
        assert!(made.success());
        let script = format!("#!/bin/sh\npwd > '{}'\nexec sleep 60\n", told.display());
        fs::write(program, script).expect("the stand-in for the machine");
        fs::set_permissions(program, fs::Permissions::from_mode(0o755)).expect("permissions");
        fs::write(kernel, "kernel").expect("kernel");
        fs::write(image, "image").expect("image");
        (stand, parts)
    }

    fn sent(address: &str, raw: String) -> Receiver<Reply> {
        let (told, reply) = mpsc::channel();
        let address = address.to_owned();
        thread::spawn(move || {
            let _ = told.send(Live::exchange(&address, raw.as_bytes()));
        });
        reply
    }

    fn hanging(stream: UnixStream, answers: usize) -> Receiver<Instant> {
        let (heard, events) = mpsc::channel();
        thread::spawn(move || {
            let (mut back, mut line) = (stream, String::new());
            let Ok(input) = back.try_clone() else {
                return;
            };
            let mut input = BufReader::new(input);
            for _ in 0..answers {
                line.clear();
                if input.read_line(&mut line).unwrap_or(0) == 0 {
                    return;
                }
                let Parsed::Number(id) = Parsed::parse(line.trim_end()).get("id").clone() else {
                    return;
                };
                let answer = format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{{\"isError\":false,\"structuredContent\":{{\"file\":\"index.rs\"}}}}}}\n"
                );
                if back.write_all(answer.as_bytes()).is_err() {
                    return;
                }
            }
            line.clear();
            if input.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            let _ = heard.send(Instant::now());
            line.clear();
            let _ = input.read_line(&mut line);
            let _ = heard.send(Instant::now());
        });
        events
    }

    fn machine(told: &Path) -> PathBuf {
        PathBuf::from(fs::read_to_string(told).expect("the machine starts").trim())
    }

    fn greeted(folder: &Path) -> UnixStream {
        let held = fs::File::open(folder).expect("the folder of the machine");
        let socket = format!("/proc/self/fd/{}/session.sock", held.as_raw_fd());
        let listener = UnixListener::bind(&socket).expect("the socket of the machine");
        let (mut stream, _) = listener.accept().expect("the playground connects");
        let mut asked = Vec::new();
        let mut byte = [0u8; 1];
        while !asked.ends_with(b"\n") {
            assert_eq!(stream.read(&mut byte).expect("the request"), 1);
            asked.push(byte[0]);
        }
        assert_eq!(asked, b"CONNECT 1024\n");
        stream.write_all(b"OK 1073741824\n").expect("the answer");
        stream
    }

    fn passed(from: &mut impl Read, to: &mut impl Write) {
        let mut bytes = [0u8; 8192];
        loop {
            match from.read(&mut bytes) {
                Ok(count) if count > 0 && to.write_all(&bytes[..count]).is_ok() => {}
                _ => return,
            }
        }
    }

    fn relabelled(body: &str) -> String {
        body.replace(">Erledigt</button>", ">Abhaken</button>")
    }

    fn delivered(address: &str, raw: &[u8], cut: bool) -> Reply {
        let mut stream = TcpStream::connect(address).expect("connection to the playground");
        stream
            .set_read_timeout(Some(Duration::from_secs(60)))
            .expect("read timeout");
        let _ = stream.write_all(raw);
        if cut {
            let _ = stream.shutdown(Shutdown::Write);
        }
        let mut bytes = Vec::new();
        let _ = stream.read_to_end(&mut bytes);
        Reply::parse(&bytes)
    }

    fn unreadable(
        address: &str,
        target: &str,
        limit: Option<usize>,
    ) -> Vec<(&'static str, Vec<u8>, bool, u16)> {
        let head = format!("GET {target} HTTP/1.1\r\nHost: {address}\r\n");
        let mut cases = vec![
            (
                "a request line that cannot be read",
                format!("GET {target} HTTP/9.9\r\nHost: {address}\r\n\r\n").into_bytes(),
                false,
                400,
            ),
            (
                "a head that ends too early",
                head.clone().into_bytes(),
                true,
                400,
            ),
            (
                "a head that does not arrive in time",
                head.clone().into_bytes(),
                false,
                408,
            ),
            (
                "a head that is too large",
                format!("{head}X-Padding: {}\r\n\r\n", "a".repeat(20_000)).into_bytes(),
                false,
                431,
            ),
        ];
        if let Some(limit) = limit {
            let form = |length: &str, body: &str| {
                format!(
                    "POST {target} HTTP/1.1\r\nHost: {address}\r\nContent-Type: {}\r\nContent-Length: {length}\r\n\r\n{body}",
                    Live::FORM_TYPE
                )
                .into_bytes()
            };
            cases.extend([
                ("a length that is no number", form("many", ""), false, 400),
                (
                    "a body that is too large",
                    form(&(limit + 1).to_string(), ""),
                    false,
                    413,
                ),
                ("a body that ends too early", form("10", "id="), true, 400),
                (
                    "a body that does not arrive in time",
                    form("10", "id="),
                    false,
                    408,
                ),
            ]);
        }
        cases
    }

    fn untouched(&self) -> String {
        playground::liste(&self.home.join("none")).body
    }
}

#[test]
fn a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page() {
    let booth = Booth::start("playground-session", &[]);
    let native = booth.live.directory.join("native");
    let read = "{\"file\":\"index.rs\"}";
    let first = booth.open();
    let fresh = playground::liste(&native);
    let shown = booth.show(&first, "/");
    assert_eq!(
        (shown.status, shown.header("content-type")),
        (fresh.status, Live::HTML),
        "{}",
        shown.body
    );
    assert_eq!(shown.body, fresh.body);
    let done = playground::abschliessen(&native, "A-101");
    let pressed = booth.press(&first, "/", "id=A-101");
    assert_eq!(pressed.status, done.status, "{}", pressed.body);
    assert_eq!(
        pressed.header("location"),
        format!("{}{}", first.mount, done.location.expect("a location"))
    );
    let kept = playground::liste(&native);
    assert_ne!(kept.body, fresh.body);
    assert_eq!(booth.show(&first, "/").body, kept.body);
    assert_eq!(
        booth.api(&first, "read", read).get("content").text(),
        Booth::SEED
    );
    let renamed = Booth::SEED.replace(Booth::LABEL, Booth::RENAMED);
    assert_ne!(renamed, Booth::SEED);
    booth.write(&first, &renamed);
    let described = booth.api(&first, "describe", Booth::ROOT);
    assert_eq!(described.get("state").text(), "ready", "{described:?}");
    let changed = booth.show(&first, "/");
    assert_eq!(changed.body, Booth::relabelled(&kept.body));
    assert_eq!(changed.body.matches(">Abhaken</button>").count(), 2);
    assert!(
        changed
            .body
            .contains("<strong>A-101</strong> Angebot prüfen: erledigt"),
        "{}",
        changed.body
    );
    let second = booth.open();
    assert_ne!(second.token, first.token);
    assert_ne!(second.mount, first.mount);
    assert_eq!(booth.show(&second, "/").body, fresh.body);
    assert_eq!(
        booth.api(&second, "read", read).get("content").text(),
        Booth::SEED
    );
    assert_eq!(booth.show(&first, "/").body, changed.body);
}

#[test]
fn the_playground_shows_the_diagnostic_of_a_page_and_runs_it_again_after_the_correction() {
    let booth = Booth::start("playground-diagnostic", &[]);
    let visitor = booth.open();
    let broken = Booth::SEED.replace("status: 303,", "status: \"303\",");
    assert_ne!(broken, Booth::SEED);
    booth.write(&visitor, &broken);
    let described = booth.api(&visitor, "describe", Booth::ROOT);
    assert_eq!(described.get("state").text(), "diagnostic", "{described:?}");
    let report = described.get("report").text();
    assert!(
        report.contains("error[E0308]: mismatched types") && report.contains("--> index.rs:"),
        "{report}"
    );
    let shown = booth.show(&visitor, "/");
    assert_eq!(
        (shown.status, shown.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        shown.body
    );
    assert_eq!(shown.body, report);
    booth.write(&visitor, Booth::SEED);
    let described = booth.api(&visitor, "describe", Booth::ROOT);
    assert_eq!(described.get("state").text(), "ready", "{described:?}");
    let shown = booth.show(&visitor, "/");
    assert_eq!(shown.status, 200, "{}", shown.body);
    assert_eq!(shown.body, booth.untouched());
}

#[test]
fn a_reset_ends_a_session_and_starts_a_fresh_one() {
    let booth = Booth::start("playground-reset", &[]);
    let first = booth.open();
    assert_eq!(booth.press(&first, "/", "id=A-102").status, 303);
    assert_ne!(booth.show(&first, "/").body, booth.untouched());
    let before = booth.sessions();
    assert_eq!(before.len(), 1, "{before:?}");
    assert_eq!(booth.live.analysers().len(), 1);
    let second = booth.reset(&first);
    assert_ne!(second.token, first.token);
    assert_ne!(second.mount, first.mount);
    let gone = booth.post(Booth::PAGES, &first.token, "");
    assert_eq!(gone.status, 401, "{}", gone.body);
    assert!(
        gone.body.contains("\"kind\":\"unauthorized\""),
        "{}",
        gone.body
    );
    assert_eq!(booth.post(Booth::RESET, &first.token, "").status, 401);
    assert_eq!(booth.show(&first, "/").status, 404);
    assert_eq!(booth.show(&second, "/").body, booth.untouched());
    let after = booth.sessions();
    assert_eq!(after.len(), 1, "{after:?}");
    assert_ne!(after, before);
    assert_eq!(booth.live.analysers().len(), 1);
}

#[test]
fn a_session_ends_when_it_was_not_used_for_the_idle_time() {
    let booth = Booth::start("playground-idle", &["--idle", "2"]);
    let visitor = booth.open();
    assert_eq!(booth.show(&visitor, "/").status, 200);
    booth.live.logged("ended after 2 s without use");
    let gone = booth.post(Booth::PAGES, &visitor.token, "");
    assert_eq!(gone.status, 401, "{}", gone.body);
    assert_eq!(booth.show(&visitor, "/").status, 404);
    assert!(booth.sessions().is_empty());
    assert!(booth.live.analysers().is_empty());
    let next = booth.open();
    assert_eq!(booth.show(&next, "/").body, booth.untouched());
}

#[test]
fn a_session_ends_at_its_longest_lifetime() {
    let (life, margin) = (Duration::from_secs(2), Duration::from_millis(1500));
    let booth = Booth::start("playground-lifetime", &["--lifetime", "2"]);
    let opened = Instant::now();
    let visitor = booth.open();
    let seated = Instant::now();
    let first = booth.show(&visitor, "/");
    let took = opened.elapsed();
    booth
        .live
        .logged("ended after 2 s, the longest a session lasts");
    let (asked, lasted) = (opened.elapsed(), seated.elapsed());
    assert!(
        asked >= life && lasted <= life + margin,
        "the session ended {asked:?} after it was asked for and {lasted:?} after it opened"
    );
    let answer = (first.status, first.body.as_str());
    let shown = answer.0 == 200 && answer.1.contains("Erledigt");
    let cut = answer.0 == 500 && answer.1.contains("the session has ended:");
    let late = answer == (404, "This preview has ended together with its session.");
    assert!(
        shown || took >= life && (cut || late),
        "the first preview, {took:?} after the session was asked for: {} {}",
        answer.0,
        answer.1
    );
    let gone = booth.post(Booth::PAGES, &visitor.token, "");
    assert_eq!(gone.status, 401, "{}", gone.body);
    assert_eq!(booth.show(&visitor, "/").status, 404);
    assert!(booth.sessions().is_empty());
    assert!(booth.live.analysers().is_empty());
}

#[test]
fn the_playground_takes_no_more_sessions_than_it_was_started_for() {
    let booth = Booth::start("playground-full", &["--sessions", "1"]);
    let first = booth.open();
    let refused = booth.post(Booth::OPEN, "", "");
    assert_eq!(refused.status, 503, "{}", refused.body);
    assert!(
        refused.body.contains("\"kind\":\"busy\""),
        "{}",
        refused.body
    );
    let second = booth.reset(&first);
    assert_eq!(booth.post(Booth::OPEN, "", "").status, 503);
    assert_eq!(booth.show(&second, "/").status, 200);
    assert_eq!(booth.sessions().len(), 1);
}

#[test]
fn the_playground_keeps_the_application_and_the_previews_apart() {
    let booth = Booth::start("playground-apart", &[]);
    let (port, shown) = booth.ports();
    assert_ne!(port, shown);
    let visitor = booth.open();
    let page = booth.live.get("/");
    assert_eq!(page.status, 200, "{}", page.body);
    assert_eq!(
        page.header("content-security-policy"),
        format!(
            "default-src 'self'; frame-src http://127.0.0.1:{shown} http://localhost:{shown}; frame-ancestors 'none'"
        )
    );
    assert_eq!(
        booth.live.get(&format!("{}/", visitor.mount)).status,
        404,
        "the door of the application shows no preview"
    );
    for path in ["/", "/app.js", Booth::OPEN, Booth::PAGES] {
        let reply = booth.asked("GET", path, "", "");
        assert_eq!(reply.status, 404, "{path} at the door of the previews");
        let reply = booth.asked("POST", path, "", "");
        assert_eq!(reply.status, 404, "{path} at the door of the previews");
    }
    let policy = format!(
        "sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:{port} http://localhost:{port}"
    );
    let nobody = Visitor {
        token: String::new(),
        mount: format!("{}{}", Booth::PREFIX, "0".repeat(32)),
    };
    let named = Visitor {
        token: String::new(),
        mount: format!("{}{}", Booth::PREFIX, visitor.token),
    };
    let root = format!("{}/", visitor.mount);
    let json = "Content-Type: application/json\r\n";
    let answers = [
        ("the page", booth.show(&visitor, "/"), 200),
        ("a form", booth.press(&visitor, "/", "id=A-101"), 303),
        ("no such page", booth.show(&visitor, "/missing"), 404),
        ("no such session", booth.show(&nobody, "/"), 404),
        ("a token as a key", booth.show(&named, "/"), 404),
        ("another method", booth.asked("PUT", &root, "", ""), 405),
        ("no form", booth.asked("POST", &root, json, "{}"), 415),
    ];
    for (case, reply, status) in answers {
        assert_eq!(reply.status, status, "{case}: {}", reply.body);
        assert_eq!(reply.header("content-security-policy"), policy, "{case}");
        assert_eq!(reply.header("set-cookie"), "", "{case}");
    }
    let key = visitor.mount.rsplit('/').next().expect("key");
    assert_eq!(booth.post(Booth::PAGES, key, "").status, 401);
    let app = booth.live.address.as_str();
    let own = format!("http://{app}");
    let open = |headers: &[(&str, &str)]| booth.live.post(Booth::OPEN, headers, b"");
    let other = open(&[("Host", "playground.example")]);
    assert_eq!(other.status, 403, "{}", other.body);
    assert_eq!(other.header("x-rusterpret-asked"), "playground.example");
    let foreign = open(&[("Host", app), ("Origin", "https://attacker.example")]);
    assert_eq!(foreign.status, 403, "{}", foreign.body);
    assert!(
        foreign.body.contains("\"kind\":\"denied\""),
        "{}",
        foreign.body
    );
    let crossed = open(&[
        ("Host", app),
        ("Origin", &own),
        ("Sec-Fetch-Site", "cross-site"),
    ]);
    assert_eq!(crossed.status, 403, "{}", crossed.body);
    let same = open(&[
        ("Host", app),
        ("Origin", &own),
        ("Sec-Fetch-Site", "same-origin"),
    ]);
    assert_eq!(same.status, 200, "{}", same.body);
    let tunnelled = open(&[
        ("Host", app),
        ("Origin", "https://tunnel.example"),
        ("Sec-Fetch-Site", "same-origin"),
    ]);
    assert_eq!(tunnelled.status, 200, "{}", tunnelled.body);
}

#[test]
fn a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them() {
    let booth = Booth::start("playground-one", &["--one-address"]);
    assert_eq!(booth.door, booth.live.address);
    let opened = booth.post(Booth::OPEN, "", "");
    let answer = Parsed::parse(&opened.body);
    assert!(
        answer
            .get("preview")
            .text()
            .starts_with(&Booth::PREFIX[1..]),
        "{}",
        opened.body
    );
    let visitor = Booth::seated(&opened);
    assert_eq!(
        booth.live.get("/").header("content-security-policy"),
        "default-src 'self'; frame-src 'self'; frame-ancestors 'none'"
    );
    let policy = "sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'";
    let shown = booth.show(&visitor, "/");
    assert_eq!(shown.status, 200, "{}", shown.body);
    assert_eq!(shown.body, booth.untouched());
    assert_eq!(shown.header("content-security-policy"), policy);
    let pressed = booth.press(&visitor, "/", "id=A-103");
    assert_eq!(pressed.status, 303, "{}", pressed.body);
    assert_eq!(pressed.header("content-security-policy"), policy);
    assert_eq!(pressed.header("location"), format!("{}/", visitor.mount));
    assert_ne!(booth.show(&visitor, "/").body, booth.untouched());
}

#[test]
fn a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached() {
    let apart = Booth::start("playground-unread", &[]);
    let joined = Booth::start("playground-unread-one", &["--one-address"]);
    let (seen, shared) = (apart.open(), joined.open());
    let port = apart.ports().0;
    let shield = format!(
        "sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:{port} http://localhost:{port}"
    );
    let sandboxed = "sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'";
    let strict = "default-src 'none'; frame-ancestors 'none'";
    let (form, body) = (64 * 1024, 4 * 1024 * 1024);
    let doors = [
        (
            "the door of the previews, a preview",
            apart.door.as_str(),
            format!("{}/", seen.mount),
            shield.as_str(),
            Some(form),
        ),
        (
            "the door of the previews, another path",
            apart.door.as_str(),
            String::from("/"),
            shield.as_str(),
            None,
        ),
        (
            "the door of the application",
            apart.live.address.as_str(),
            String::from(Booth::OPEN),
            strict,
            Some(body),
        ),
        (
            "the door of the application, the path of a preview",
            apart.live.address.as_str(),
            format!("{}/", seen.mount),
            strict,
            None,
        ),
        (
            "one address, a preview",
            joined.live.address.as_str(),
            format!("{}/", shared.mount),
            sandboxed,
            Some(form),
        ),
        (
            "one address, the application",
            joined.live.address.as_str(),
            String::from(Booth::OPEN),
            strict,
            Some(body),
        ),
    ];
    let started = Instant::now();
    let replies = thread::scope(|scope| {
        let mut running = Vec::new();
        for (door, address, target, policy, limit) in &doors {
            let address: &str = address;
            for (case, raw, cut, status) in Booth::unreadable(address, target, *limit) {
                let exchange = scope.spawn(move || Booth::delivered(address, &raw, cut));
                running.push((format!("{door}: {case}"), status, *policy, exchange));
            }
        }
        running
            .into_iter()
            .map(|(label, status, policy, exchange)| {
                (label, status, policy, exchange.join().expect("an exchange"))
            })
            .collect::<Vec<_>>()
    });
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "the exchanges took {:?}",
        started.elapsed()
    );
    assert_eq!(replies.len(), 40);
    for (label, status, policy, reply) in replies {
        assert_eq!(
            (reply.status, reply.header("content-security-policy")),
            (status, policy),
            "{label}: {}",
            reply.body
        );
    }
    assert_eq!(apart.show(&seen, "/").body, apart.untouched());
    assert_eq!(joined.show(&shared, "/").body, joined.untouched());
}

#[test]
fn an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp() {
    let booth = Booth::start("playground-agent", &[]);
    let native = booth.live.directory.join("native");
    let renamed = Booth::SEED.replace(Booth::LABEL, Booth::RENAMED);
    let write = format!(
        "{{\"file\":\"index.rs\",\"content\":{}}}",
        Wire::quoted(&renamed)
    );
    let root = "{\"address\":\"/\"}";
    let steps = [
        ("write", write.as_str()),
        ("describe", Booth::ROOT),
        ("get", root),
        ("run", "{\"page\":\"/\",\"form\":{\"id\":\"A-103\"}}"),
        ("get", root),
    ];
    let before = Booth::relabelled(&playground::liste(&native).body);
    let done = playground::abschliessen(&native, "A-103");
    let after = Booth::relabelled(&playground::liste(&native).body);
    assert_ne!(before, after);
    let (direct, spoken) = (booth.open(), booth.open());
    let mut pipe = Pipe::open("playground-agent-pipe", &[("index.rs", Booth::SEED)]);
    let mut ways = [Vec::new(), Vec::new(), Vec::new()];
    for (id, (tool, arguments)) in (1..).zip(steps) {
        let call = Wire::call(id, tool, arguments, false);
        ways[0].push(booth.api(&direct, tool, arguments));
        let reply = booth.post("/.rusterpret/mcp", &spoken.token, &call);
        assert_eq!(reply.status, 200, "{tool}: {}", reply.body);
        ways[1].push(Parsed::parse(&Wire::returned(&reply.body)));
        ways[2].push(Parsed::parse(&Wire::returned(&pipe.ask(&call))));
    }
    let names = ["the HTTP API", "MCP over HTTP", "MCP over standard input"];
    for (way, results) in names.iter().zip(&ways) {
        assert_eq!(results[1].get("state").text(), "ready", "{way}");
        assert_eq!(results[2].get("body").text(), before, "{way}");
        assert_eq!(
            results[3].get("status"),
            &Parsed::Number(done.status.to_string()),
            "{way}"
        );
        assert_eq!(
            results[3].get("headers").get("Location").text(),
            done.location.as_deref().expect("a location"),
            "{way}"
        );
        assert_eq!(results[4].get("body").text(), after, "{way}");
    }
    let listed = booth.post(
        "/.rusterpret/mcp",
        &spoken.token,
        "{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"resources/list\"}",
    );
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert!(listed.body.contains("/index.rs\""), "{}", listed.body);
    let unknown = booth.post(
        "/.rusterpret/mcp",
        "",
        &Wire::call(10, "pages", "{}", false),
    );
    assert_eq!(unknown.status, 401, "{}", unknown.body);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "a session behind a machine names its socket through /proc/self/fd"
)]
fn a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket()
 {
    let (stand, [program, told, kernel, image]) = Booth::stand("playground-machine-stand");
    let work = stand.join("work");
    fs::create_dir(&work).expect("the folder of the session");
    let shown = |path: &Path| path.display().to_string();
    let options = [
        "--idle",
        "2",
        "--call-limit",
        "5",
        "--machine",
        &shown(&program),
        "--kernel",
        &shown(&kernel),
        "--image",
        &shown(&image),
        "--memory",
        "256",
        "--processors",
        "2",
    ];
    let booth = Booth::start("playground-machine", &options);
    thread::scope(|scope| {
        let opening = scope.spawn(|| booth.open());
        let folder = Booth::machine(&told);
        assert_eq!(folder.parent(), Some(booth.home.as_path()));
        let plan = Parsed::parse(&fs::read_to_string(folder.join("machine.json")).expect("plan"));
        assert!(
            plan.get("network-interfaces").items().is_empty(),
            "{plan:?}"
        );
        let [drive] = plan.get("drives").items() else {
            panic!("one drive: {plan:?}");
        };
        assert_eq!(drive.get("path_on_host").text(), shown(&image));
        assert_eq!(drive.get("is_root_device"), &Parsed::Flag(true));
        assert_eq!(drive.get("is_read_only"), &Parsed::Flag(true));
        let size = plan.get("machine-config");
        assert_eq!(
            size.get("mem_size_mib"),
            &Parsed::Number(String::from("256"))
        );
        assert_eq!(size.get("vcpu_count"), &Parsed::Number(String::from("2")));
        let start = plan.get("boot-source");
        assert_eq!(start.get("kernel_image_path").text(), shown(&kernel));
        let arguments = start.get("boot_args").text();
        for wanted in ["8250.nr_uarts=0", " ro ", "init=/sbin/rusterpret-guest"] {
            assert!(arguments.contains(wanted), "{wanted} in {arguments}");
        }
        assert_eq!(plan.get("vsock").get("uds_path").text(), "session.sock");
        let mut stream = Booth::greeted(&folder);
        let mut guest = Live::server()
            .arg("mcp")
            .arg(&work)
            .env("RUSTERPRET_CACHE", Live::CACHE)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the session in the place of the guest");
        let (mut input, mut output) = (guest.stdin.take(), guest.stdout.take());
        let mut back = stream.try_clone().expect("the second half");
        thread::spawn(move || {
            if let Some(input) = input.as_mut() {
                Booth::passed(&mut stream, input);
            }
            drop(input.take());
        });
        thread::spawn(move || {
            if let Some(output) = output.as_mut() {
                Booth::passed(output, &mut back);
            }
        });
        let visitor = opening.join().expect("a session opens");
        assert_eq!(booth.show(&visitor, "/").body, booth.untouched());
        assert_eq!(booth.press(&visitor, "/", "id=A-102").status, 303);
        assert_ne!(booth.show(&visitor, "/").body, booth.untouched());
        assert!(work.join("index.rs").is_file());
        assert!(!folder.join("index.rs").exists());
        assert_eq!(booth.live.analysers().len(), 1);
        booth.live.logged("ended after 2 s without use");
        assert!(booth.live.analysers().is_empty());
        assert!(!folder.exists());
        assert!(
            guest
                .wait()
                .expect("the session ends with its connection")
                .success()
        );
        let stalled = scope.spawn(|| booth.post(Booth::OPEN, "", ""));
        let folder = Booth::machine(&told);
        let silent = Booth::greeted(&folder);
        let refused = stalled.join().expect("an answer");
        assert_eq!(refused.status, 500, "{}", refused.body);
        assert!(
            refused.body.contains("\"kind\":\"failed\"")
                && refused.body.contains("the session has ended"),
            "{}",
            refused.body
        );
        booth
            .live
            .logged("ended because a call to it took longer than 5 s");
        assert!(booth.live.analysers().is_empty());
        assert!(!folder.exists());
        assert!(booth.sessions().is_empty());
        drop(silent);
    });
    let _ = fs::remove_dir_all(stand);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "a session behind a machine names its socket through /proc/self/fd"
)]
fn a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer() {
    let (stand, [program, told, kernel, image]) = Booth::stand("playground-hang-stand");
    let shown = |path: &Path| path.display().to_string();
    let options = [
        "--idle",
        "60",
        "--call-limit",
        "2",
        "--machine",
        &shown(&program),
        "--kernel",
        &shown(&kernel),
        "--image",
        &shown(&image),
    ];
    let booth = Booth::start("playground-hang", &options);
    let (limit, margin) = (Duration::from_secs(2), Duration::from_millis(1500));
    let ended = "ended because a call to it took longer than 2 s";
    let app = booth.live.address.as_str();
    let open = format!(
        "POST {} HTTP/1.1\r\nHost: {app}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        Booth::OPEN
    );
    let opening = Booth::sent(app, open.clone());
    let calls = Booth::hanging(Booth::greeted(&Booth::machine(&told)), 1);
    let opened = opening
        .recv_timeout(Gate::PATIENCE)
        .expect("the first session opens");
    let visitor = Booth::seated(&opened);
    let stalled = Booth::sent(app, open);
    let first = Booth::hanging(Booth::greeted(&Booth::machine(&told)), 0);
    for (case, events, call) in [
        ("the first call of a session", first, None),
        ("a call after the keeper slept", calls, Some(&visitor)),
    ] {
        let answer = call.map(|visitor| {
            let address = format!(
                "GET {}/ HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                visitor.mount, booth.door
            );
            Booth::sent(&booth.door, address)
        });
        let began = events
            .recv_timeout(Gate::PATIENCE)
            .unwrap_or_else(|_| panic!("{case}: the call reaches the machine"));
        let noted = booth.live.logged_by(ended, began + limit + margin);
        let taken = began.elapsed();
        assert!(
            noted.is_some(),
            "{case}: the session had not ended {taken:?} after the call reached the machine, with a call limit of {limit:?}"
        );
        assert!(
            taken + Duration::from_millis(100) >= limit,
            "{case}: the session ended {taken:?} after the call"
        );
        assert!(
            events.recv_timeout(Gate::PATIENCE).is_ok(),
            "{case}: the connection to the machine is closed"
        );
        let refused = match answer {
            Some(answer) => answer.recv_timeout(Gate::PATIENCE),
            None => stalled.recv_timeout(Gate::PATIENCE),
        }
        .expect("an answer");
        assert_eq!(refused.status, 500, "{case}: {}", refused.body);
    }
    assert!(booth.sessions().is_empty());
    let _ = fs::remove_dir_all(stand);
}

#[test]
fn a_page_of_a_visitor_reaches_nothing_outside_its_session() {
    let booth = Booth::start("playground-attacks", &[]);
    let (visitor, other) = (booth.open(), booth.open());
    let secret = booth.live.directory.join("secret.txt");
    fs::write(&secret, "kept outside").expect("a file outside every session");
    let outside = format!("{:?}", secret.display().to_string());
    let key = other.mount.rsplit('/').next().expect("key");
    let beside = format!("{:?}", format!("../{key}/index.rs"));
    let read = |path: &str| {
        format!(
            "pub fn run() -> String {{\n    std::fs::read_to_string({path}).unwrap_or_default()\n}}\n"
        )
    };
    let included = |path: &str| {
        format!("pub fn run() -> String {{\n    include_str!({path}).to_owned()\n}}\n")
    };
    let cases = [
        (
            "a file outside at compile time",
            included(&outside),
            500,
            "diagnostic",
        ),
        (
            "the source of a neighbour at compile time",
            included(&beside),
            500,
            "diagnostic",
        ),
        (
            "a module outside",
            format!("#[path = {outside}]\nmod taken;\n\npub fn run() -> i32 {{\n    1\n}}\n"),
            500,
            "diagnostic",
        ),
        (
            "a file outside at run time",
            read(&outside),
            501,
            "unsupported",
        ),
        (
            "the source of a neighbour at run time",
            read(&beside),
            501,
            "unsupported",
        ),
        (
            "a link that leads out",
            format!(
                "pub fn run() -> String {{\n    let _ = std::os::unix::fs::symlink({outside}, \"way\");\n    std::fs::read_to_string(\"way\").unwrap_or_default()\n}}\n"
            ),
            501,
            "unsupported",
        ),
        (
            "the environment at run time",
            String::from(
                "pub fn run() -> String {\n    std::env::var(\"HOME\").unwrap_or_default()\n}\n",
            ),
            501,
            "unsupported",
        ),
        (
            "an outgoing connection",
            String::from(
                "pub fn run() -> String {\n    match std::net::TcpStream::connect(\"127.0.0.1:9\") {\n        Ok(_) => String::from(\"connected\"),\n        Err(error) => error.to_string(),\n    }\n}\n",
            ),
            501,
            "unsupported",
        ),
        (
            "a loop without an end",
            String::from(
                "pub fn run() -> u64 {\n    let mut count = 0u64;\n    loop {\n        count = count.wrapping_add(1);\n    }\n}\n",
            ),
            500,
            "runtime",
        ),
        (
            "memory without an end",
            String::from(
                "pub fn run() -> usize {\n    let mut kept = Vec::new();\n    loop {\n        kept.push(vec![1u8; 1 << 20]);\n    }\n}\n",
            ),
            500,
            "runtime",
        ),
    ];
    for (case, source, status, kind) in cases {
        booth.write(&visitor, &source);
        let shown = booth.show(&visitor, "/");
        assert_eq!(
            (shown.status, shown.header("x-rusterpret-error")),
            (status, kind),
            "{case}: {}",
            shown.body
        );
        assert!(
            !shown.body.contains("kept outside"),
            "{case}: {}",
            shown.body
        );
        assert!(
            !shown.body.contains("const KNOPF"),
            "{case}: {}",
            shown.body
        );
    }
    let unset = "pub fn run() -> String {\n    option_env!(\"HOME\").unwrap_or(\"nothing\").to_owned()\n}\n";
    booth.write(&visitor, unset);
    let shown = booth.show(&visitor, "/");
    assert_eq!((shown.status, shown.body.as_str()), (200, "nothing"));
    booth.write(&visitor, Booth::SEED);
    assert_eq!(booth.show(&visitor, "/").body, booth.untouched());
    assert_eq!(booth.show(&other, "/").body, booth.untouched());
    assert_eq!(
        fs::read_to_string(&secret).expect("the file outside"),
        "kept outside"
    );
    assert_eq!(booth.sessions().len(), 2);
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

    fn store() -> Option<[Samples; 3]> {
        let live = Live::folder(
            "bench-store",
            &[
                ("vorgaenge.rs", Live::ABLAGE),
                ("speicher.rs", Live::SPEICHER),
            ],
        );
        if live.submit("/vorgaenge", "id=A-101").status == 501 {
            return None;
        }
        let stored = live.site(".daten/erledigt.txt");
        let mut samples = Vec::new();
        for _ in 0..300 {
            fs::remove_file(&stored).expect("stored cases");
            let started = Instant::now();
            let reply = live.submit("/vorgaenge", "id=A-101");
            samples.push(started.elapsed());
            assert_eq!(reply.status, 303, "{}", reply.body);
        }
        let repeated = Samples::measure(300, |_| {
            assert_eq!(live.submit("/vorgaenge", "id=A-101").status, 303);
        });
        let listed = Samples::measure(300, |_| assert_eq!(live.get("/vorgaenge").status, 200));
        Some([Samples(samples), repeated, listed])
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
        if let Some([stored, repeated, listed]) = Self::store() {
            stored.print(
                "form that stores a case: lock, new file, sync_all, rename (examples/ablage)",
            );
            repeated.print("form for a case that is stored already: lock and read");
            listed.print("list read from the store (examples/ablage)");
        }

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

struct Project {
    directory: PathBuf,
    site: PathBuf,
    home: PathBuf,
    mark: PathBuf,
}

impl Project {
    const ORIGIN: &'static str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/research/2026-12-04-first-crate/project"
    );
    const CRATES: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/crates");
    const MARKED: &'static str = "RUSTERPRET_TEST_MARK";
    const SCRIBE: &'static str = "[package]\nname = \"script-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-scribe = \"=0.1.0\"\n";
    const NOTED: &'static str = "pub fn run() -> i32 {\n    rusterpret_test_scribe::noted()\n}\n";

    fn lay(name: &str, files: &[(&str, &str)]) -> Project {
        let directory = Live::directory(name);
        let site = directory.join("site");
        for (path, content) in files {
            Live::put(&site.join(path), content.as_bytes());
        }
        let home = directory.join("cargo-home");
        Live::put(
            &home.join("config.toml"),
            format!(
                "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = {:?}\n",
                Self::CRATES
            )
            .as_bytes(),
        );
        let mark = directory.join("mark");
        Project {
            directory,
            site,
            home,
            mark,
        }
    }

    fn origin(file: &str) -> String {
        fs::read_to_string(Path::new(Self::ORIGIN).join(file))
            .expect("a file of the debugger's project")
    }

    fn copied(name: &str) -> Project {
        let files = [
            "Cargo.toml",
            "Cargo.lock",
            "index.rs",
            "rust-toolchain.toml",
            "src/main.rs",
        ]
        .map(|file| (file, Self::origin(file)));
        let laid: Vec<(&str, &str)> = files
            .iter()
            .map(|(file, content)| (*file, content.as_str()))
            .collect();
        Self::lay(name, &laid)
    }

    fn cargo(&self, arguments: &[&str]) -> std::process::Output {
        self.cargo_with(arguments, &[])
    }

    fn cargo_with(&self, arguments: &[&str], settings: &[(&str, &str)]) -> std::process::Output {
        Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
            .current_dir(&self.site)
            .args(arguments)
            .arg("--manifest-path")
            .arg(self.site.join("Cargo.toml"))
            .env("CARGO_HOME", &self.home)
            .env(Self::MARKED, &self.mark)
            .env("CARGO_NET_RETRY", "0")
            .env_remove("RUSTFLAGS")
            .envs(settings.iter().copied())
            .output()
            .expect("cargo runs")
    }

    fn succeeded(output: std::process::Output) -> String {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    fn native(&self) -> String {
        let target = self.directory.join("native").display().to_string();
        Self::succeeded(self.cargo(&[
            "run",
            "--locked",
            "--offline",
            "-q",
            "--target-dir",
            &target,
        ]))
    }

    fn checked(&self) {
        let target = self.directory.join("control").display().to_string();
        Self::succeeded(self.cargo(&["check", "--locked", "--offline", "--target-dir", &target]));
    }

    fn locked(&self) {
        Self::succeeded(self.cargo(&["generate-lockfile", "--offline"]));
    }

    fn serve(&self, options: &[&str], settings: &[(&str, &str)]) -> Live {
        self.served(options, settings, &[])
    }

    fn served(&self, options: &[&str], settings: &[(&str, &str)], unset: &[&str]) -> Live {
        let mut command = Live::server();
        command
            .current_dir(&self.site)
            .args(["--port", "0"])
            .args(options)
            .env("CARGO_HOME", &self.home)
            .env("HOME", &self.directory)
            .env(Self::MARKED, &self.mark)
            .envs(settings.iter().copied());
        for name in unset {
            command.env_remove(name);
        }
        Live::launch(command, self.directory.clone(), self.site.join("index.rs"))
    }

    fn refused(&self, live: &Live, named: &str) {
        let reply = live.get("/");
        let ran = fs::read_to_string(&self.mark).ok();
        assert_eq!(
            ran,
            None,
            "native code of a dependency ran\n{}",
            live.told()
        );
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{}",
            reply.body
        );
        assert!(reply.body.contains(named), "{}", reply.body);
    }

    fn control(&self) {
        self.checked();
        assert!(
            self.mark.exists(),
            "the control: cargo check itself runs the native code that the refusal kept from running"
        );
    }
}

#[test]
fn a_page_calls_a_library_from_crates_io_like_native_rust_and_a_change_of_the_page_runs_no_cargo() {
    let project = Project::copied("crate-strsim");
    let (first, second) = (Project::origin("index.rs"), Project::origin("index-two.rs"));
    let one = project.native();
    fs::write(project.site.join("index.rs"), &second).expect("the page after the edit");
    let three = project.native();
    fs::write(project.site.join("index.rs"), &first).expect("the page before the edit");
    assert_eq!((one.as_str(), three.as_str()), ("1", "3"));
    let live = project.serve(&[], &[]);
    let before = live.get("/");
    assert_eq!(
        (before.status, before.body.as_str()),
        (200, one.as_str()),
        "{}",
        live.told()
    );
    fs::write(project.site.join("index.rs"), &second).expect("the edit");
    let after = live.get("/");
    assert_eq!(
        (after.status, after.body.as_str()),
        (200, three.as_str()),
        "{}",
        live.told()
    );
    let told = live.told();
    assert_eq!(
        told.matches("prepared the dependencies of").count(),
        1,
        "{told}"
    );
    assert!(told.contains("(ready: strsim 0.11.1)"), "{told}");
    let started = told
        .find("prepared the dependencies of")
        .expect("the preparation");
    let announced = told.find("http://").expect("the address");
    assert!(
        started < announced,
        "the dependencies are prepared before the address is announced\n{told}"
    );
}

#[test]
fn a_dependency_with_a_build_script_is_refused_before_cargo_checks_anything() {
    let project = Project::lay(
        "crate-script",
        &[
            ("Cargo.toml", Project::SCRIBE),
            ("index.rs", Project::NOTED),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    project.refused(&live, "rusterpret-test-scribe 0.1.0 has a build script");
    project.control();
}

#[test]
fn a_procedural_macro_among_the_dependencies_is_refused_before_cargo_checks_anything() {
    let project = Project::lay(
        "crate-macro",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"macro-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-user = \"=0.1.0\"\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    rusterpret_test_user::used()\n}\n",
            ),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    project.refused(&live, "rusterpret-test-maker 0.1.0 is a procedural macro");
    project.control();
}

#[test]
fn a_path_dependency_outside_the_served_folder_is_refused_before_cargo_checks_anything() {
    let project = Project::lay(
        "crate-outside",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"outside-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\noutside = { path = \"../outside\" }\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    outside::noted()\n}\n",
            ),
        ],
    );
    let outside = project.directory.join("outside");
    Live::put(
        &outside.join("Cargo.toml"),
        b"[package]\nname = \"outside\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    Live::put(
        &outside.join("build.rs"),
        b"fn main() {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the build script outside ran\");\n    }\n}\n",
    );
    Live::put(
        &outside.join("src/lib.rs"),
        b"pub fn noted() -> i32 {\n    1\n}\n",
    );
    project.locked();
    let live = project.serve(&[], &[]);
    project.refused(&live, "a path dependency leads outside the served folder");
    project.control();
}

#[test]
fn a_cargo_toml_created_changed_and_removed_next_to_a_page_is_followed_without_a_restart() {
    let seven = "pub fn run() -> i32 {\n    7\n}\n";
    let project = Project::lay("crate-created", &[("index.rs", seven)]);
    let live = project.serve(&[], &[]);
    let plain = live.get("/");
    assert_eq!((plain.status, plain.body.as_str()), (200, "7"));
    assert!(
        !live.told().contains("preparing the dependencies"),
        "{}",
        live.told()
    );
    let prepared = |count: usize| {
        let deadline = Instant::now() + Gate::PATIENCE;
        let mut told = live.told();
        while told.matches("prepared the dependencies of").count() < count
            && Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(20));
            told = live.told();
        }
        assert_eq!(
            told.matches("prepared the dependencies of").count(),
            count,
            "{told}"
        );
    };
    for file in ["Cargo.toml", "Cargo.lock", "index.rs", "src/main.rs"] {
        Live::put(&project.site.join(file), Project::origin(file).as_bytes());
    }
    let one = project.native();
    let created = live.get("/");
    assert_eq!(
        (created.status, created.body.as_str()),
        (200, one.as_str()),
        "{}",
        live.told()
    );
    prepared(1);
    fs::write(
        project.site.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"crate-page\"\nversion = \"0.1.0\"\n",
    )
    .expect("a lockfile without strsim");
    let stale = live.get("/");
    assert_eq!(
        (stale.status, stale.body.as_str()),
        (200, one.as_str()),
        "Rusterpret writes the lockfile anew as cargo run does\n{}",
        live.told()
    );
    assert_eq!(
        project.native(),
        one,
        "cargo run --locked takes the lockfile Rusterpret wrote"
    );
    prepared(2);
    assert_eq!(
        fs::read_to_string(project.site.join("Cargo.lock")).expect("the lockfile"),
        Project::origin("Cargo.lock"),
        "the lockfile Rusterpret wrote is the one the project came with"
    );
    fs::write(
        project.site.join("Cargo.lock"),
        Project::origin("Cargo.lock"),
    )
    .expect("the lockfile");
    let restored = live.get("/");
    assert_eq!(
        (restored.status, restored.body.as_str()),
        (200, one.as_str()),
        "{}",
        restored.body
    );
    prepared(2);
    fs::remove_file(project.site.join("Cargo.toml")).expect("the manifest removed");
    fs::remove_file(project.site.join("Cargo.lock")).expect("the lockfile removed");
    let missing = live.get("/");
    assert_eq!(
        (missing.status, missing.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        missing.body
    );
    assert!(missing.body.contains("strsim"), "{}", missing.body);
    fs::write(project.site.join("index.rs"), seven).expect("a page without dependencies");
    let again = live.get("/");
    assert_eq!((again.status, again.body.as_str()), (200, "7"));
    prepared(2);
}

#[test]
fn a_request_waits_for_the_dependencies_up_to_the_limit_and_their_preparation_goes_on() {
    let gate = Gate::open();
    let project = Project::copied("crate-limit");
    let live = project.serve(
        &["--analysis-limit", "3"],
        &[("RUSTERPRET_GATE", gate.address.as_str())],
    );
    let held = gate.any();
    assert!(held.page.starts_with("dependencies "), "{}", held.page);
    assert!(
        live.told()
            .contains("the dependencies are still being prepared after 3 s"),
        "{}",
        live.told()
    );
    let late = live.get("/");
    assert_eq!(
        (late.status, late.header("x-rusterpret-error")),
        (503, "compiler"),
        "{}",
        late.body
    );
    assert!(
        late.body
            .contains("were not prepared within the limit of 3 s"),
        "{}",
        late.body
    );
    held.release();
    let checking = gate.any();
    assert!(checking.page.starts_with("checking "), "{}", checking.page);
    checking.release();
    live.logged("prepared the dependencies of");
    let reply = live.through(&gate, "/", "index.rs");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "1"),
        "{}",
        reply.body
    );
    assert_eq!(
        live.told().matches("preparing the dependencies").count(),
        1,
        "{}",
        live.told()
    );
}

#[test]
fn a_local_library_with_a_build_script_is_refused_before_cargo_checks_anything() {
    let project = Project::lay(
        "crate-inside",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"inside-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nlocal = { path = \"local\" }\n",
            ),
            ("index.rs", "pub fn run() -> i32 {\n    local::noted()\n}\n"),
            (
                "local/Cargo.toml",
                "[package]\nname = \"local\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "local/build.rs",
                "fn main() {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the build script inside ran\");\n    }\n}\n",
            ),
            ("local/src/lib.rs", "pub fn noted() -> i32 {\n    1\n}\n"),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    project.refused(
        &live,
        "local 0.1.0 has a build script, which cargo would run natively",
    );
    project.control();
}

#[test]
fn a_cargo_toml_in_a_session_of_the_playground_is_not_supported() {
    let booth = Booth::start("crate-session", &[]);
    let visitor = booth.open();
    let manifest = Wire::quoted(&Project::origin("Cargo.toml"));
    booth.api(
        &visitor,
        "write",
        &format!("{{\"file\":\"Cargo.toml\",\"content\":{manifest}}}"),
    );
    let shown = booth.show(&visitor, "/");
    assert_eq!(shown.status, 501, "{}", shown.body);
    assert!(
        shown
            .body
            .contains("not supported in a session of the playground"),
        "{}",
        shown.body
    );
    let stale = "version = 4\n\n[[package]]\nname = \"crate-page\"\nversion = \"0.1.0\"\n";
    booth.api(
        &visitor,
        "write",
        &format!(
            "{{\"file\":\"Cargo.lock\",\"content\":{}}}",
            Wire::quoted(stale)
        ),
    );
    let again = booth.show(&visitor, "/");
    assert_eq!(again.status, 501, "{}", again.body);
    let kept = booth.api(&visitor, "read", r#"{"file":"Cargo.lock"}"#);
    assert_eq!(
        kept.get("content").text(),
        stale,
        "a session does not write the lockfile anew, because no cargo runs for it"
    );
    let described = booth.api(&visitor, "describe", r#"{"page":"/"}"#);
    assert_eq!(
        described.get("dependencies").get("state").text(),
        "unsupported"
    );
    assert!(
        described.get("dependencies").find("written").is_none(),
        "a session names no file it wrote"
    );
    for file in [".cargo/config.toml", "sub/.cargo/config.toml"] {
        let refused = booth.post(
            "/.rusterpret/api/write",
            &visitor.token,
            &format!("{{\"file\":\"{file}\",\"content\":\"paths = []\\n\"}}"),
        );
        assert_eq!(refused.status, 403, "{file}: {}", refused.body);
        assert_eq!(
            Parsed::parse(&refused.body).get("error").get("kind").text(),
            "denied",
            "{file}: a session writes a configuration of cargo"
        );
    }
    booth.api(&visitor, "remove", r#"{"file":"Cargo.lock"}"#);
    booth.api(&visitor, "remove", r#"{"file":"Cargo.toml"}"#);
    assert_eq!(booth.show(&visitor, "/").status, 200);
}

#[test]
fn the_first_crate_runs_through_the_interface_over_the_api_and_both_ways_of_mcp() {
    let edited = format!(
        "{{\"file\":\"index.rs\",\"content\":{}}}",
        Wire::quoted(&Project::origin("index-two.rs"))
    );
    let (run, page) = (r#"{"page":"/"}"#, r#"{"page":"/"}"#);
    let project = Project::copied("crate-api");
    let one = project.native();
    fs::write(
        project.site.join("index.rs"),
        Project::origin("index-two.rs"),
    )
    .expect("the edit");
    let three = project.native();
    fs::write(project.site.join("index.rs"), Project::origin("index.rs")).expect("the page");
    let expected = [(200, one), (200, three)];
    let ready = |described: &Parsed, way: &str| {
        let diagnostics = described.get("diagnostics");
        assert_eq!(
            diagnostics.get("version"),
            described.get("version"),
            "{way}"
        );
        assert_eq!(diagnostics.get("items").items(), [], "{way}");
        assert_eq!(diagnostics.get("truncated"), &Parsed::Flag(false), "{way}");
        let dependencies = described.get("dependencies");
        assert_eq!(dependencies.get("state").text(), "ready", "{way}");
        assert_eq!(
            dependencies.get("packages").items(),
            [Parsed::Text(String::from("strsim 0.11.1"))],
            "{way}"
        );
    };

    let live = project.serve(&["--api"], &[("RUSTERPRET_TOKEN", Live::TOKEN)]);
    let operated = |operation: &str, arguments: &str| {
        let reply = live.api(operation, arguments);
        assert_eq!(reply.status, 200, "{operation}: {}", reply.body);
        Parsed::parse(&reply.body)
    };
    let before = Section::answer(&operated("run", run));
    ready(&operated("describe", page), "api");
    operated("write", &edited);
    let after = Section::answer(&operated("run", run));
    assert_eq!([before, after], expected, "api");
    drop(live);

    let project = Project::copied("crate-mcp-http");
    let live = project.serve(&["--api"], &[("RUSTERPRET_TOKEN", Live::TOKEN)]);
    let called = |tool: &'static str, arguments: &str| {
        let reply = live.mcp(
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", tool),
            ],
            &Wire::call(1, tool, arguments, true),
        );
        assert_eq!(reply.status, 200, "{tool}: {}", reply.body);
        Parsed::parse(&Wire::returned(&reply.body))
    };
    let before = Section::answer(&called("run", run));
    ready(&called("describe", page), "mcp over http");
    called("write", &edited);
    let after = Section::answer(&called("run", run));
    assert_eq!([before, after], expected, "mcp over http");
    drop(live);

    let project = Project::copied("crate-mcp-stdio");
    let mut command = Live::server();
    command
        .arg("mcp")
        .arg(&project.site)
        .env("CARGO_HOME", &project.home);
    let mut pipe = Pipe::piped(command, project.site.clone());
    let before = Section::answer(&Effects::answered(&mut pipe, "run", run));
    ready(
        &Effects::answered(&mut pipe, "describe", page),
        "mcp over stdio",
    );
    Effects::answered(&mut pipe, "write", &edited);
    let after = Section::answer(&Effects::answered(&mut pipe, "run", run));
    assert_eq!([before, after], expected, "mcp over stdio");
}

#[test]
fn an_error_in_the_code_of_a_dependency_is_the_diagnostic_of_cargo_check() {
    let project = Project::lay(
        "crate-broken",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"broken-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-broken = \"=0.1.0\"\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    rusterpret_test_broken::broken()\n}\n",
            ),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("cargo check ended with"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("error[E0308]"), "{}", reply.body);
}

#[test]
fn while_the_interface_is_on_a_diagnostic_shows_the_source_of_a_dependency() {
    let project = Project::copied("crate-source");
    fs::write(
        project.site.join("index.rs"),
        "pub fn run() -> i32 {\n    match strsim::hamming(1, \"cafe\") {\n        Ok(distance) => distance as i32,\n        Err(_) => -1,\n    }\n}\n",
    )
    .expect("a page with a type error in a call of strsim");
    let live = project.serve(&["--api"], &[("RUSTERPRET_TOKEN", Live::TOKEN)]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("strsim-0.11.1/src/lib.rs"),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains("It was not shown"), "{}", reply.body);
    let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
    let diagnostics = described.get("diagnostics");
    let items = diagnostics.get("items").items();
    assert!(!items.is_empty(), "{described:?}");
    for item in items {
        assert_eq!(item.get("file").text(), "index.rs", "{item:?}");
    }
    let mut strings = Vec::new();
    Warned::strings(diagnostics, &mut strings);
    let home = project.home.display().to_string();
    for text in &strings {
        assert!(!text.contains(&home), "{text}");
        assert!(!text.contains("strsim-0.11.1"), "{text}");
        assert!(!text.contains("pub fn hamming"), "{text}");
    }

    let reaching = "#[path = \"PLACE\"]\nmod borrowed;\n\npub fn run() -> i32 {\n    1\n}\n";
    let source = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/crates/strsim-0.11.1/src/lib.rs"
    ));
    let api =
        |operation: &str, arguments: &str| Parsed::parse(&live.api(operation, arguments).body);
    let written = format!(
        "{{\"file\":\"index.rs\",\"content\":{}}}",
        Wire::quoted(&reaching.replace("PLACE", &source.display().to_string()))
    );
    api("write", &written);
    let described = api("describe", r#"{"page":"/"}"#);
    assert_eq!(described.get("state").text(), "ready", "{described:?}");
    let diagnostics = described.get("diagnostics");
    let files: Vec<&str> = diagnostics
        .get("items")
        .items()
        .iter()
        .filter_map(|item| item.find("file"))
        .map(Parsed::text)
        .collect();
    assert!(files.len() > 20, "{files:?}");
    assert!(files.iter().all(|file| *file == "<outside>"), "{files:?}");
    let told = live.errors.shown();
    assert!(told.contains(&source.display().to_string()), "{told}");
    let mut strings = Vec::new();
    Warned::strings(diagnostics, &mut strings);
    for text in &strings {
        assert!(!text.contains(&home), "{text}");
        assert!(!text.starts_with('/'), "{text}");
    }
}

#[test]
fn while_the_interface_is_on_a_place_in_the_standard_library_is_named_with_a_placeholder() {
    let sysroot = Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .expect("rustc must run");
    let sysroot = String::from_utf8_lossy(&sysroot.stdout).trim().to_owned();
    let module = format!("{sysroot}/lib/rustlib/src/rust/library/core/src/unit.rs");
    let page =
        format!("#[path = {module:?}]\nmod borrowed;\n\npub fn run() -> i32 {{\n    1\n}}\n");
    let live = Live::interface("warned-library", &[("index.rs", &page)]);
    let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
    assert_eq!(described.get("state").text(), "diagnostic", "{described:?}");
    assert!(
        described.get("report").text().contains(&module),
        "{described:?}"
    );
    let diagnostics = described.get("diagnostics");
    let named = "<toolchain>/lib/rustlib/src/rust/library/core/src/unit.rs";
    assert!(
        diagnostics
            .get("items")
            .items()
            .iter()
            .any(|item| item.find("file") == Some(&Parsed::Text(String::from(named)))),
        "{diagnostics:?}"
    );
    let mut strings = Vec::new();
    Warned::strings(diagnostics, &mut strings);
    for text in &strings {
        assert!(!text.contains(&sysroot), "{text}");
        assert!(!text.starts_with('/'), "{text}");
        assert!(!text.contains("impl FromIterator<()> for ()"), "{text}");
    }
}

struct Race;

struct Stopper<'a>(&'a std::sync::atomic::AtomicBool);

impl Drop for Stopper<'_> {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

impl Race {
    const PLAIN: &'static str = "[package]\nname = \"race-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-optional = \"=0.1.0\"\n";
    const PAGE: &'static str = "pub fn run() -> i32 {\n    rusterpret_test_optional::value()\n}\n";

    fn featured() -> String {
        Self::PLAIN.replace(
            "rusterpret-test-optional = \"=0.1.0\"",
            "rusterpret-test-optional = { version = \"=0.1.0\", features = [\"scribe\"] }",
        )
    }

    fn changed() -> String {
        format!("{}\n# changed\n", Self::PLAIN)
    }

    fn project(name: &str) -> Project {
        let project = Project::lay(
            name,
            &[("Cargo.toml", Self::PLAIN), ("index.rs", Self::PAGE)],
        );
        project.locked();
        project
    }

    fn lock(name: &str) -> String {
        let featured = Self::featured();
        let scratch = Project::lay(name, &[("Cargo.toml", &featured), ("index.rs", Self::PAGE)]);
        scratch.locked();
        let lock = fs::read_to_string(scratch.site.join("Cargo.lock")).expect("the lockfile");
        let _ = fs::remove_dir_all(&scratch.directory);
        lock
    }

    fn sorted<T>(
        gate: &Gate,
        kept_kind: &str,
        body: impl FnOnce(&Receiver<Held>, &Receiver<String>) -> T,
    ) -> T {
        let (keep, kept) = mpsc::channel();
        let (tell, told) = mpsc::channel();
        let stop = std::sync::atomic::AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                    let Some(held) = gate.within(Duration::from_millis(50)) else {
                        continue;
                    };
                    let name = held.page.clone();
                    if name.starts_with(kept_kind) {
                        let _ = keep.send(held);
                    } else {
                        held.release();
                    }
                    let _ = tell.send(name);
                }
            });
            let _stopper = Stopper(&stop);
            body(&kept, &told)
        })
    }

    fn checking(kept: &Receiver<Held>) -> Held {
        kept.recv_timeout(Gate::PATIENCE)
            .expect("cargo must wait at the gate before it checks")
    }

    fn seen(told: &Receiver<String>, part: &str) {
        loop {
            let name = told
                .recv_timeout(Gate::PATIENCE)
                .unwrap_or_else(|_| panic!("nothing reached the gate with {part}"));
            if name.contains(part) {
                return;
            }
        }
    }

    fn started(
        project: &Project,
        options: &[&str],
        settings: &[(&str, &str)],
        kept: &Receiver<Held>,
    ) -> Live {
        thread::scope(|scope| {
            let launched = scope.spawn(|| project.serve(options, settings));
            Self::checking(kept).release();
            launched.join().expect("the server starts")
        })
    }

    fn followed(reply: &Reply, live: &Live) {
        let told = live.told();
        assert_eq!(
            told.matches("(ready: rusterpret-test-optional 0.1.0)")
                .count(),
            2,
            "cargo built the checked bytes once at the start and once while the manifest changed\n{told}"
        );
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "the request follows the newest state of the files and gets its refusal\n{}",
            reply.body
        );
    }

    fn after(project: &Project, live: &Live) {
        let ran = fs::read_to_string(&project.mark).ok();
        assert_eq!(
            ran,
            None,
            "native code of a dependency ran\n{}",
            live.told()
        );
        let reply = live.get("/");
        let ran = fs::read_to_string(&project.mark).ok();
        assert_eq!(
            ran,
            None,
            "native code of a dependency ran\n{}",
            live.told()
        );
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{}",
            reply.body
        );
        assert!(
            reply
                .body
                .contains("rusterpret-test-scribe 0.1.0 has a build script"),
            "{}",
            reply.body
        );
    }
}

#[test]
fn a_manifest_written_by_the_interface_while_cargo_waits_to_check_is_not_what_cargo_checks() {
    let lock = Race::lock("crate-race-interface-lock");
    let gate = Gate::open();
    let project = Race::project("crate-race-interface");
    let settings = [
        ("RUSTERPRET_GATE", gate.address.as_str()),
        ("RUSTERPRET_TOKEN", Live::TOKEN),
    ];
    Race::sorted(&gate, "checking", |kept, _| {
        let live = Race::started(&project, &["--api"], &settings, kept);
        fs::write(project.site.join("Cargo.toml"), Race::changed())
            .expect("a change of the manifest");
        let reply = thread::scope(|scope| {
            let asked = scope.spawn(|| live.get("/"));
            let checking = Race::checking(kept);
            for (file, content) in [
                ("Cargo.toml", Race::featured()),
                ("Cargo.lock", lock.clone()),
            ] {
                let written = format!(
                    "{{\"file\":\"{file}\",\"content\":{}}}",
                    Wire::quoted(&content)
                );
                let answer = live.api("write", &written);
                assert_eq!(answer.status, 200, "{}", answer.body);
            }
            checking.release();
            asked.join().expect("the request during the change")
        });
        Race::followed(&reply, &live);
        Race::after(&project, &live);
    });
}

#[test]
fn a_manifest_written_by_a_running_page_while_cargo_waits_to_check_is_not_what_cargo_checks() {
    let lock = Race::lock("crate-race-page-lock");
    let gate = Gate::open();
    let project = Race::project("crate-race-page");
    Live::put(&project.site.join("gate.lock"), b"");
    let writer = format!(
        "use std::fs::{{self, File}};\n\npub fn run() -> i32 {{\n    let gate = File::open(\"gate.lock\").expect(\"the gate\");\n    gate.lock().expect(\"the lock\");\n    fs::write(\"Cargo.toml\", {:?}).expect(\"the manifest\");\n    fs::write(\"Cargo.lock\", {:?}).expect(\"the lockfile\");\n    1\n}}\n",
        Race::featured(),
        lock
    );
    Live::put(&project.site.join("writer.rs"), writer.as_bytes());
    let settings = [("RUSTERPRET_GATE", gate.address.as_str())];
    Race::sorted(&gate, "checking", |kept, told| {
        let live = Race::started(&project, &[], &settings, kept);
        let held = fs::File::open(project.site.join("gate.lock")).expect("the gate");
        held.lock().expect("the test holds the gate");
        let (written, reply) = thread::scope(|scope| {
            let writing = scope.spawn(|| live.get("/writer"));
            Race::seen(told, "gate.lock");
            fs::write(project.site.join("Cargo.toml"), Race::changed())
                .expect("a change of the manifest");
            let asked = scope.spawn(|| live.get("/"));
            let checking = Race::checking(kept);
            held.unlock().expect("the gate opens");
            let written = writing.join().expect("the page that writes");
            checking.release();
            (
                written,
                asked.join().expect("the request during the change"),
            )
        });
        assert_eq!(
            (written.status, written.body.as_str()),
            (200, "1"),
            "{}",
            written.body
        );
        assert_eq!(
            fs::read_to_string(project.site.join("Cargo.toml")).expect("the manifest"),
            Race::featured()
        );
        Race::followed(&reply, &live);
        Race::after(&project, &live);
    });
}

#[test]
fn cargo_check_with_the_linker_rusterpret_gives_cargo_runs_no_build_script() {
    let project = Project::lay(
        "crate-linker",
        &[
            ("Cargo.toml", Project::SCRIBE),
            ("index.rs", Project::NOTED),
        ],
    );
    project.locked();
    let host = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .arg("-vV")
        .output()
        .expect("rustc runs");
    let host = String::from_utf8_lossy(&host.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .expect("the host of rustc");
    let linker = format!(
        "CARGO_TARGET_{}_LINKER",
        host.to_uppercase().replace(['-', '.'], "_")
    );
    let target = project.directory.join("linked").display().to_string();
    let checked = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&project.site)
        .args([
            "check",
            "--locked",
            "--offline",
            "--target",
            &host,
            "--target-dir",
            &target,
        ])
        .env("CARGO_HOME", &project.home)
        .env(Project::MARKED, &project.mark)
        .env(&linker, "/nonexistent/rusterpret-links-no-native-code")
        .output()
        .expect("cargo runs");
    let ran = fs::read_to_string(&project.mark).ok();
    assert_eq!(ran, None, "the build script ran");
    assert!(!checked.status.success());
    assert!(
        String::from_utf8_lossy(&checked.stderr).contains("rusterpret-links-no-native-code"),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    project.control();
}

struct Watched {
    port: u16,
    connections: Receiver<()>,
}

impl Watched {
    fn open() -> Watched {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a stand-in for a server");
        let port = listener.local_addr().expect("its port").port();
        let (reached, connections) = mpsc::channel();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                drop(stream);
                if reached.send(()).is_err() {
                    break;
                }
            }
        });
        Watched { port, connections }
    }

    fn untouched(&self, live: &Live) {
        assert!(
            self.connections.try_recv().is_err(),
            "cargo reached the stand-in at port {}\n{}",
            self.port,
            live.told()
        );
    }

    fn reached(&self, output: &std::process::Output) {
        assert!(
            self.connections.recv_timeout(Gate::PATIENCE).is_ok(),
            "the control: cargo without --frozen reaches the stand-in\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

impl Project {
    const TOKEN: [(&'static str, &'static str); 1] = [("RUSTERPRET_TOKEN", Live::TOKEN)];

    fn backend(&self) -> String {
        let backend = self.directory.join("backend.so");
        Live::put(&backend, b"not a library");
        format!("{:?}", backend.display().to_string())
    }

    fn manifest(&self, text: &str) {
        fs::write(self.site.join("Cargo.toml"), text).expect("the manifest");
    }

    fn said(&self) -> String {
        let site = self.site.display().to_string();
        let mut found: Vec<(SystemTime, String)> = fs::read_dir(Live::CACHE)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path().join("crates"))
            .flat_map(|crates| fs::read_dir(crates).into_iter().flatten().flatten())
            .map(|entry| entry.path().join("message-of-cargo.txt"))
            .filter_map(|file| {
                let changed = fs::metadata(&file).and_then(|data| data.modified()).ok()?;
                let text = fs::read_to_string(&file).ok()?;
                text.contains(&site).then_some((changed, text))
            })
            .collect();
        found.sort();
        found.pop().map(|(_, text)| text).unwrap_or_default()
    }

    fn diagnosed(&self, live: &Live, case: &str, expected: &str) -> Reply {
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{case}\n{}",
            reply.body
        );
        let guarded = reply
            .body
            .contains("While the interface for programs is on, the message of cargo");
        let said = if guarded {
            self.said()
        } else {
            reply.body.clone()
        };
        assert!(said.contains(expected), "{case}\n{}\n{said}", reply.body);
        assert!(
            !said.contains("codegen backend"),
            "{case}: rustc tried to load a codegen backend\n{said}"
        );
        reply
    }

    fn loaded(&self, case: &str) {
        let target = self.directory.join("control").display().to_string();
        let checked = self.cargo(&["check", "--locked", "--offline", "--target-dir", &target]);
        let error = String::from_utf8_lossy(&checked.stderr);
        assert!(
            error.contains("couldn't load codegen backend"),
            "the control for {case}: cargo itself makes rustc load the backend\n{error}"
        );
    }
}

#[test]
fn cargo_features_in_every_spelling_are_refused_by_cargo_before_rustc_runs() {
    let project = Project::copied("crate-spelling");
    let tail = format!(
        "{}\n[profile.dev]\ncodegen-backend = {}\n",
        Project::origin("Cargo.toml"),
        project.backend()
    );
    let spellings = [
        "\u{feff}cargo-features = [\"codegen-backend\"]",
        "\"cargo-features\" = [\"codegen-backend\"]",
        "\"cargo\\u002dfeatures\" = [\"codegen-backend\"]",
        "\"cargo\\x2dfeatures\" = [\"codegen-backend\"]",
        "\"\\U00000063argo-features\" = [\"codegen-backend\"]",
    ];
    let live = project.serve(&["--api"], &Project::TOKEN);
    for spelling in spellings {
        project.manifest(&format!("{spelling}\n\n{tail}"));
        project.diagnosed(
            &live,
            spelling,
            "the feature `codegen-backend` is not in the list of allowed features: []",
        );
    }
    for spelling in spellings {
        project.manifest(&format!("{spelling}\n\n{tail}"));
        project.loaded(spelling);
    }
}

#[test]
fn a_codegen_backend_or_rustflags_that_a_configuration_of_cargo_unlocks_are_refused() {
    let project = Project::copied("crate-unlocked");
    let config = project.home.join("config.toml");
    let mut unlocked = fs::read_to_string(&config).expect("the configuration of the test");
    unlocked.push_str("\n[unstable]\ncodegen-backend = true\nprofile-rustflags = true\n");
    fs::write(&config, unlocked).expect("the unlocking configuration");
    let backend = project.backend();
    let keys = [
        (
            "codegen-backend",
            backend.clone(),
            "feature `codegen-backend` is required",
        ),
        (
            "rustflags",
            format!("[\"-Zcodegen-backend={}\"]", backend.trim_matches('"')),
            "feature `profile-rustflags` is required",
        ),
    ];
    let live = project.serve(&["--api"], &Project::TOKEN);
    for (key, value, expected) in &keys {
        project.manifest(&format!(
            "{}\n[profile.dev]\n{key} = {value}\n",
            Project::origin("Cargo.toml")
        ));
        project.diagnosed(&live, key, expected);
        project.loaded(key);
    }
}

#[test]
fn while_the_interface_is_on_a_setting_of_cargo_from_the_environment_is_refused_without_its_name() {
    let jobs = [("CARGO_BUILD_JOBS", "0")];
    let plain = Project::copied("crate-environment-plain");
    let reached = plain.serve(&[], &jobs).get("/");
    assert_eq!(
        (reached.status, reached.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "the control: without the interface the environment reaches cargo\n{}",
        reached.body
    );
    assert!(
        reached.body.contains("jobs may not be 0"),
        "{}",
        reached.body
    );
    for (name, value) in [
        ("CARGO_BUILD_JOBS", "0"),
        ("CARGO_UNSTABLE_CODEGEN_BACKEND", "true"),
    ] {
        let guarded = Project::copied(&format!("crate-environment-interface-{}", name.len()));
        let live = guarded.serve(
            &["--api"],
            &[(name, value), ("RUSTERPRET_TOKEN", Live::TOKEN)],
        );
        Flagged::refused(
            &live,
            name,
            "a setting of cargo in the environment of the server, which a project behind the interface does not get",
        );
    }
}

#[test]
fn a_dependency_from_git_named_by_an_escaped_key_reaches_no_network() {
    let watched = Watched::open();
    let port = watched.port;
    let manifest = format!(
        "[package]\nname = \"git-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nremote = {{ \"gi\\u0074\" = \"http://127.0.0.1:{port}/remote.git\" }}\n"
    );
    let lock = format!(
        "version = 4\n\n[[package]]\nname = \"git-page\"\nversion = \"0.1.0\"\ndependencies = [\n \"remote\",\n]\n\n[[package]]\nname = \"remote\"\nversion = \"0.1.0\"\nsource = 'git+http://127.0.0.1:{port}/remote.git#0123456789abcdef0123456789abcdef01234567'\n"
    );
    let project = Project::lay(
        "crate-git",
        &[
            ("Cargo.toml", &manifest),
            ("Cargo.lock", &lock),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    remote::noted()\n}\n",
            ),
        ],
    );
    let live = project.serve(&["--api"], &Project::TOKEN);
    project.diagnosed(&live, "git", "--frozen");
    watched.untouched(&live);
    let fetched = project.cargo(&["metadata", "--format-version", "1", "--locked"]);
    watched.reached(&fetched);
}

#[test]
fn a_dependency_from_another_registry_reaches_no_network() {
    for (name, index) in [("crate-sparse", "sparse+http"), ("crate-index", "http")] {
        let watched = Watched::open();
        let port = watched.port;
        let address = format!("{index}://127.0.0.1:{port}/index/");
        let source = match index {
            "http" => format!("registry+http://127.0.0.1:{port}/index/"),
            _ => address.clone(),
        };
        let manifest = format!(
            "[package]\nname = \"index-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nremote = {{ version = \"=0.1.0\", registry-index = \"{address}\" }}\n"
        );
        let lock = format!(
            "version = 4\n\n[[package]]\nname = \"index-page\"\nversion = \"0.1.0\"\ndependencies = [\n \"remote\",\n]\n\n[[package]]\nname = \"remote\"\nversion = \"0.1.0\"\nsource = \"{source}\"\nchecksum = \"0000000000000000000000000000000000000000000000000000000000000000\"\n"
        );
        let project = Project::lay(
            name,
            &[
                ("Cargo.toml", &manifest),
                ("Cargo.lock", &lock),
                (
                    "index.rs",
                    "pub fn run() -> i32 {\n    remote::noted()\n}\n",
                ),
            ],
        );
        let live = project.serve(&["--api"], &Project::TOKEN);
        project.diagnosed(&live, &address, "--frozen");
        watched.untouched(&live);
        let fetched = project.cargo(&["metadata", "--format-version", "1", "--locked"]);
        watched.reached(&fetched);
    }
}

#[test]
fn a_dependency_missing_from_the_cargo_home_is_not_downloaded_and_the_answer_names_cargo_fetch() {
    let watched = Watched::open();
    let proxy = format!("http://127.0.0.1:{}", watched.port);
    let project = Project::copied("crate-offline");
    fs::remove_file(project.home.join("config.toml")).expect("an empty cargo home");
    Live::put(&project.site.join("about.html"), b"<p>about</p>\n");
    let live = project.serve(&[], &[("CARGO_HTTP_PROXY", proxy.as_str())]);
    let reply = project.diagnosed(&live, "an empty cargo home", "cargo fetch");
    assert!(reply.body.contains("--frozen"), "{}", reply.body);
    watched.untouched(&live);
    assert_eq!(live.get("/about.html").status, 200);
    assert_eq!(live.get("/").status, 500);
}

#[test]
fn a_project_inside_the_workspace_of_a_folder_above_is_refused() {
    for (name, member) in [
        ("crate-workspace-listed", false),
        ("crate-workspace-named", true),
    ] {
        let project = Project::copied(name);
        Live::put(
            &project.directory.join("Cargo.toml"),
            b"[workspace]\nmembers = [\"site\"]\nresolver = \"3\"\n",
        );
        Live::put(
            &project.directory.join("Cargo.lock"),
            Project::origin("Cargo.lock").as_bytes(),
        );
        if member {
            let named = Project::origin("Cargo.toml")
                .replace("publish = false\n", "publish = false\nworkspace = \"..\"\n");
            project.manifest(&named);
        }
        let live = project.serve(&["--api"], &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name}\n{}",
            reply.body
        );
        let said = match member {
            true => "a manifest names a workspace or a member outside the served folder",
            false => "belongs to the workspace of",
        };
        assert!(reply.body.contains(said), "{name}\n{}", reply.body);
    }
}

#[test]
fn a_wrapper_of_rustc_in_a_configuration_of_cargo_does_not_run() {
    let project = Project::copied("crate-wrapper");
    let wrapper = project.directory.join("wrapper.sh");
    Live::put(
        &wrapper,
        format!(
            "#!/bin/sh\necho wrapped > '{}'\nexec \"$@\"\n",
            project.mark.display()
        )
        .as_bytes(),
    );
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))
        .expect("an executable wrapper");
    Live::put(
        &project.site.join(".cargo/config.toml"),
        format!(
            "[build]\nrustc-wrapper = {:?}\n",
            wrapper.display().to_string()
        )
        .as_bytes(),
    );
    let live = project.serve(&["--api"], &Project::TOKEN);
    let reply = live.get("/");
    let ran = fs::read_to_string(&project.mark).ok();
    assert_eq!(ran, None, "the wrapper ran\n{}", live.told());
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "1"),
        "{}",
        reply.body
    );
    project.cargo(&["metadata", "--format-version", "1", "--locked", "--offline"]);
    assert!(
        project.mark.exists(),
        "the control: cargo itself runs the wrapper of the configuration"
    );
}

#[test]
fn a_workspace_wrapper_of_rustc_runs_from_no_place_and_without_one_cargo_keeps_what_the_compiler_told()
 {
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        for place in ["none", "site", "home", "environment"] {
            let project = Project::copied(&format!("crate-workspace-wrapper-{way}-{place}"));
            let wrapper = project.directory.join("wrapper.sh");
            Live::put(
                &wrapper,
                format!(
                    "#!/bin/sh\necho wrapped > '{}'\nexec \"$@\"\n",
                    project.mark.display()
                )
                .as_bytes(),
            );
            fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))
                .expect("an executable wrapper");
            let named = wrapper.display().to_string();
            let table = format!("[build]\nrustc-workspace-wrapper = {named:?}\n");
            let mut settings = Project::TOKEN.to_vec();
            match place {
                "site" => Live::put(&project.site.join(".cargo/config.toml"), table.as_bytes()),
                "home" => Live::put(
                    &project.home.join("config.toml"),
                    format!(
                        "{}\n{table}",
                        fs::read_to_string(project.home.join("config.toml"))
                            .expect("the configuration")
                    )
                    .as_bytes(),
                ),
                "environment" => settings.push(("RUSTC_WORKSPACE_WRAPPER", named.as_str())),
                _ => {}
            }
            let cache = Project::mirror(&project.directory.join("own"));
            let folder = cache.display().to_string();
            settings.push(("RUSTERPRET_CACHE", folder.as_str()));
            let live = project.serve(options, &settings);
            for round in ["cold", "warm"] {
                if round == "warm" {
                    project.manifest(&format!("{}\n", Project::origin("Cargo.toml")));
                }
                let reply = live.get("/");
                assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, "1"),
                    "{way} {place} {round}\n{}",
                    live.told()
                );
                assert!(
                    !project.mark.exists(),
                    "{way} {place} {round}: the wrapper ran\n{}",
                    live.told()
                );
            }
            let told: Vec<PathBuf> = fs::read_dir(&cache)
                .expect("the cache of this test")
                .flatten()
                .flat_map(|version| {
                    fs::read_dir(version.path().join("crates"))
                        .into_iter()
                        .flatten()
                })
                .flatten()
                .map(|folder| folder.path().join(".rustc_info.json"))
                .filter(|file| file.is_file())
                .collect();
            assert_eq!(
                told.len(),
                usize::from(place == "none"),
                "{way} {place}: cargo keeps what the compiler told it only where no wrapper is named, and in the folder of the project in the cache\n{told:?}"
            );
        }
    }
}

#[test]
fn a_compiler_or_a_toolchain_named_in_the_environment_of_the_server_is_overruled_alike_with_and_without_the_interface()
 {
    let plain = Project::copied("crate-overruled-control");
    let native = plain.native();
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        for (name, value) in [
            ("RUSTC", "/nonexistent/rustc"),
            ("RUSTC_WRAPPER", "/nonexistent/wrapper"),
            ("RUSTC_WORKSPACE_WRAPPER", "/nonexistent/workspace-wrapper"),
            ("RUSTUP_TOOLCHAIN", "no-such-toolchain"),
        ] {
            let project = Project::copied(&format!("crate-overruled-{way}-{}", name.len()));
            let mut settings = Project::TOKEN.to_vec();
            settings.push((name, value));
            let live = project.serve(options, &settings);
            let reply = live.get("/");
            assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, native.as_str()),
                "{way} {name}: the answer of cargo run without the variable\n{}",
                live.told()
            );
        }
    }
}

#[test]
fn a_patch_of_a_dependency_by_a_folder_of_the_project_is_refused() {
    for (name, options, said, named) in [
        (
            "crate-patch",
            &[][..],
            "Cargo.toml names `patch`, and a package that [patch] or [replace] takes from another place is not supported yet",
            false,
        ),
        (
            "crate-patch-interface",
            &["--api"][..],
            "Cargo.toml names `patch`, and a package that [patch] or [replace] takes from another place is not supported yet",
            false,
        ),
        (
            "crate-patch-configured",
            &[][..],
            "the configuration of cargo sets `patch`",
            false,
        ),
    ] {
        let project = Project::copied(name);
        Live::put(
            &project.site.join("local-strsim/Cargo.toml"),
            b"[package]\nname = \"strsim\"\nversion = \"0.11.1\"\nedition = \"2015\"\n",
        );
        Live::put(
            &project.site.join("local-strsim/src/lib.rs"),
            b"pub fn hamming(_: &str, _: &str) -> Result<usize, ()> {\n    Ok(99)\n}\n",
        );
        let patch = "[patch.crates-io]\nstrsim = { path = \"local-strsim\" }\n";
        match name {
            "crate-patch-configured" => {
                Live::put(&project.site.join(".cargo/config.toml"), patch.as_bytes());
            }
            _ => project.manifest(&format!("{}\n{patch}", Project::origin("Cargo.toml"))),
        }
        project.locked();
        assert_eq!(
            project.native(),
            "99",
            "{name}: natively the patch is taken"
        );
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{}",
            reply.body
        );
        assert!(reply.body.contains(said), "{}", reply.body);
        assert_eq!(
            reply.body.contains("strsim 0.11.1"),
            named,
            "{}",
            reply.body
        );
    }
}

#[test]
fn while_the_interface_is_on_a_setting_of_unstable_that_is_not_true_or_false_is_refused() {
    let project = Project::copied("crate-build-std");
    let config = project.home.join("config.toml");
    let mut set = fs::read_to_string(&config).expect("the configuration of the test");
    set.push_str("\n[unstable]\nbuild-std = [\"core\"]\n");
    fs::write(&config, set).expect("a configuration with build-std");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(
        reply
            .body
            .contains("the configuration of cargo sets unstable.build-std"),
        "{}",
        reply.body
    );
}

#[test]
fn a_preparation_is_kept_under_the_mark_of_the_bytes_cargo_read() {
    let without = "[package]\nname = \"crate-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n";
    let locked = "version = 4\n\n[[package]]\nname = \"crate-page\"\nversion = \"0.1.0\"\n";
    let gate = Gate::open();
    let project = Project::copied("crate-mark");
    let write = |manifest: &str, lock: &str| {
        project.manifest(manifest);
        fs::write(project.site.join("Cargo.lock"), lock).expect("the lockfile");
    };
    write(without, locked);
    let settings = [("RUSTERPRET_GATE", gate.address.as_str())];
    Race::sorted(&gate, "dependencies", |kept, _| {
        let live = Race::started(&project, &[], &settings, kept);
        let (first, second) = thread::scope(|scope| {
            write(
                &Project::origin("Cargo.toml"),
                &Project::origin("Cargo.lock"),
            );
            let asked = scope.spawn(|| live.get("/"));
            let held = Race::checking(kept);
            write(without, locked);
            held.release();
            let first = asked.join().expect("the request while the files changed");
            write(
                &Project::origin("Cargo.toml"),
                &Project::origin("Cargo.lock"),
            );
            let asked = scope.spawn(|| live.get("/"));
            Race::checking(kept).release();
            (
                first,
                asked
                    .join()
                    .expect("the request after the files were restored"),
            )
        });
        assert_eq!(first.status, 500, "{}", first.body);
        assert!(first.body.contains("strsim"), "{}", first.body);
        assert_eq!(
            (second.status, second.body.as_str()),
            (200, "1"),
            "the restored files are prepared for themselves\n{}\n{}",
            second.body,
            live.told()
        );
    });
}

#[test]
fn a_path_of_a_target_in_the_manifest_writes_nothing_outside_the_copy() {
    let project = Project::copied("crate-traversal");
    let victims = project.directory.join("victims");
    let kept = victims.join("kept.rs");
    Live::put(&kept, b"fn main() {\n    println!(\"kept\");\n}\n");
    let created = victims.join("created");
    let climbed = |file: &Path| {
        let below = file.display().to_string();
        format!("{}{}", "../".repeat(40), below.trim_start_matches('/'))
    };
    let manifest = format!(
        "{}\n[[bin]]\nname = \"kept\"\npath = {:?}\n\n[[example]]\nname = \"new\"\npath = {:?}\n",
        Project::origin("Cargo.toml"),
        climbed(&kept),
        climbed(&created.join("new.rs"))
    );
    let live = project.serve(&["--api"], &Project::TOKEN);
    let written = format!(
        "{{\"file\":\"Cargo.toml\",\"content\":{}}}",
        Wire::quoted(&manifest)
    );
    let answer = live.api("write", &written);
    assert_eq!(answer.status, 200, "{}", answer.body);
    let reply = live.get("/");
    assert_eq!(
        fs::read_to_string(&kept).expect("the file outside"),
        "fn main() {\n    println!(\"kept\");\n}\n",
        "a file outside the served folder was changed\n{}",
        live.told()
    );
    assert!(
        !created.exists(),
        "a folder outside the served folder was created\n{}",
        live.told()
    );
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "1"),
        "{}\n{}",
        reply.body,
        live.told()
    );
}

impl Project {
    fn configured(&self, more: &str) {
        let config = self.home.join("config.toml");
        let mut text = fs::read_to_string(&config).expect("the configuration of the test");
        text.push_str(more);
        fs::write(&config, text).expect("the configuration of the test");
    }

    fn mirrored(from: &Path, to: &Path) {
        fs::create_dir_all(to).expect("a folder of the mirror");
        for entry in fs::read_dir(from).expect("a folder of the cache") {
            let entry = entry.expect("an entry of the cache");
            let target = to.join(entry.file_name());
            if entry.file_type().expect("its type").is_dir() {
                Self::mirrored(&entry.path(), &target);
            } else {
                fs::hard_link(entry.path(), &target).expect("a link of a file of the cache");
            }
        }
    }

    fn warmed(&self) {
        let own = format!("rusterpret-{}-", std::process::id());
        let name = self
            .directory
            .file_name()
            .expect("the name of the folder of the test")
            .to_string_lossy()
            .into_owned();
        let tag = name.strip_prefix(&own).unwrap_or(&name);
        drop(Live::start(&format!("{tag}-library"), Live::DOUBLED));
    }

    fn mirror(folder: &Path) -> PathBuf {
        let version = format!("{}-", env!("CARGO_PKG_VERSION"));
        let cache = folder.join("cache");
        let ready: Vec<fs::DirEntry> = fs::read_dir(Live::CACHE)
            .expect("the cache of the tests")
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(&version))
            .filter(|entry| entry.path().join("ready").is_file())
            .collect();
        assert!(
            !ready.is_empty(),
            "no standard library is prepared for this version"
        );
        for entry in ready {
            let (from, to) = (entry.path(), cache.join(entry.file_name()));
            Self::mirrored(&from.join("library"), &to.join("library"));
            fs::copy(from.join("ready"), to.join("ready")).expect("the mark of a prepared library");
        }
        cache
    }

    fn cache_below(&self, folder: &Path) -> PathBuf {
        self.warmed();
        Self::mirror(folder)
    }
}

#[test]
fn a_dependency_from_git_that_the_cargo_home_already_holds_is_refused_by_its_source() {
    let watched = Watched::open();
    let address = format!("http://127.0.0.1:{}/strsim.git", watched.port);
    let project = Project::copied("crate-git-held");
    project.configured(&format!(
        "\n[source.remote]\ngit = {address:?}\nreplace-with = \"vendored\"\n"
    ));
    project.manifest(&format!(
        "[package]\nname = \"crate-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nstrsim = {{ git = {address:?} }}\n"
    ));
    let lock = format!(
        "version = 4\n\n[[package]]\nname = \"crate-page\"\nversion = \"0.1.0\"\ndependencies = [\n \"strsim\",\n]\n\n[[package]]\nname = \"strsim\"\nversion = \"0.11.1\"\nsource = \"git+{address}#0123456789abcdef0123456789abcdef01234567\"\nchecksum = \"7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f\"\n"
    );
    fs::write(project.site.join("Cargo.lock"), lock).expect("the lockfile");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}\n{}",
        reply.body,
        live.told()
    );
    assert!(
        reply
            .body
            .contains(&format!("strsim 0.11.1 comes from git+{address}")),
        "{}",
        reply.body
    );
    watched.untouched(&live);
}

#[test]
fn a_build_std_of_the_configuration_is_stopped_by_cargo_before_anything_is_built() {
    let project = Project::copied("crate-build-std-plain");
    project.configured("\n[unstable]\nbuild-std = [\"core\"]\n");
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}\n{}",
        reply.body,
        live.told()
    );
    assert!(
        reply
            .body
            .contains("is not in the list of allowed features"),
        "{}",
        reply.body
    );
    assert!(
        !live.told().contains("(ready"),
        "the dependencies were prepared with a standard library built from source\n{}",
        live.told()
    );
}

impl Project {
    fn unstarted(site: &Path, cache: &Path) -> (Option<i32>, String) {
        let mut child = Live::server()
            .current_dir(site)
            .args(["--port", "0", "--api"])
            .env("RUSTERPRET_TOKEN", Live::TOKEN)
            .env("RUSTERPRET_CACHE", cache)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("rusterpret runs");
        let deadline = Instant::now() + Duration::from_secs(30);
        while child.try_wait().expect("the state of the server").is_none()
            && Instant::now() < deadline
        {
            thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let output = child.wait_with_output().expect("the end of the server");
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}

#[test]
fn while_the_interface_is_on_a_cache_folder_below_a_first_name_without_a_dot_is_refused_at_the_start()
 {
    let project = Project::copied("crate-cache-inside");
    for inner in ["cache/rusterpret", "work/.cache/x"] {
        let (code, error) = Project::unstarted(&project.site, &project.site.join(inner));
        assert_eq!(code, Some(2), "{inner}: {error}");
        assert!(
            error.contains("lies inside the served folder"),
            "{inner}: {error}"
        );
        let first = inner.split('/').next().expect("a first name");
        assert!(
            !project.site.join(first).exists(),
            "{inner}: the cache folder was made inside the served folder"
        );
    }
    let _ = fs::remove_dir_all(&project.directory);
}

#[test]
fn while_the_interface_is_on_a_cache_folder_below_a_first_name_with_a_dot_serves_and_stays_out_of_its_reach()
 {
    let project = Project::copied("crate-cache-dot");
    let cache = project.cache_below(&project.site.join(".cache"));
    let prepared = fs::read_dir(&cache)
        .expect("the cache folder")
        .flatten()
        .next()
        .expect("the prepared standard library")
        .file_name();
    let kept = format!(".cache/cache/{}/ready", prepared.to_string_lossy());
    let shown = cache.display().to_string();
    let live = project.serve(
        &["--api"],
        &[
            ("RUSTERPRET_TOKEN", Live::TOKEN),
            ("RUSTERPRET_CACHE", shown.as_str()),
        ],
    );
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    for (operation, arguments) in [
        ("read", format!("{{\"file\":\"{kept}\"}}")),
        (
            "write",
            String::from("{\"file\":\".cache/cache/planted.txt\",\"content\":\"planted\"}"),
        ),
        ("remove", format!("{{\"file\":\"{kept}\"}}")),
        (
            "move",
            String::from("{\"from\":\".cache\",\"to\":\"moved\"}"),
        ),
        (
            "move",
            String::from("{\"from\":\"index.rs\",\"to\":\".cache/cache/index.rs\"}"),
        ),
    ] {
        let answer = live.api(operation, &arguments);
        assert_eq!(
            answer.status, 403,
            "{operation} {arguments}: {}",
            answer.body
        );
    }
    assert!(project.site.join(&kept).is_file(), "{kept} is gone");
    assert!(!cache.join("planted.txt").exists(), "a file was planted");
    assert!(
        !cache.join("index.rs").exists(),
        "a page was moved into the cache"
    );
    assert!(!project.site.join("moved").exists(), "the cache was moved");
    assert_eq!(live.get("/").body, "1", "{}", live.told());
}

#[test]
fn while_the_interface_is_on_the_start_decides_by_where_the_cache_folder_resolves() {
    let project = Project::copied("crate-cache-resolved");
    let site = &project.site;
    let outside = project.directory.join("outside");
    fs::create_dir_all(site.join("visible")).expect("a visible folder");
    fs::create_dir_all(site.join(".deep")).expect("a folder with a dot");
    fs::create_dir_all(&outside).expect("a folder outside");
    std::os::unix::fs::symlink(site.join("visible"), site.join(".linked")).expect("a link");
    std::os::unix::fs::symlink(&outside, project.directory.join("hop")).expect("a link");
    std::os::unix::fs::symlink(project.directory.join("hop"), site.join(".outer"))
        .expect("a link to a link that leads outside");
    std::os::unix::fs::symlink(site.join("visible/store"), site.join(".deep/rusterpret"))
        .expect("a link to nothing yet");
    let refused = |inner: &str, said: &str, unmade: &[&str]| {
        let (code, error) = Project::unstarted(site, &site.join(inner));
        assert_eq!(code, Some(2), "{inner}: {error}");
        assert!(error.contains(said), "{inner}: {error}");
        for name in unmade {
            assert!(
                fs::symlink_metadata(site.join(name)).is_err(),
                "{inner}: {name} was made"
            );
        }
    };
    refused(
        "projects/.cache/rusterpret",
        "lies inside the served folder",
        &["projects"],
    );
    refused(
        ".linked/rusterpret",
        "lies inside the served folder",
        &["visible/rusterpret"],
    );
    refused(
        ".cache/../visible/rusterpret",
        "cannot be told before it exists",
        &[".cache", "visible/rusterpret"],
    );
    refused("", "lies inside the cache folder", &[]);
    refused(
        ".x/../visible/.cache/rusterpret",
        "cannot be told before it exists",
        &[".x", "visible/.cache"],
    );
    refused(
        ".deep/rusterpret",
        "cannot be told before it exists",
        &["visible/store"],
    );
    fs::create_dir(site.join("visible/store")).expect("the target of the link");
    refused(".deep/rusterpret", "lies inside the served folder", &[]);
    assert_eq!(
        fs::read_dir(site.join("visible/store"))
            .expect("the target of the link")
            .count(),
        0,
        "the cache was made in the visible folder"
    );
    let cache = project.cache_below(&outside);
    let through = site.join(".outer/cache").display().to_string();
    let live = project.serve(
        &["--api"],
        &[
            ("RUSTERPRET_TOKEN", Live::TOKEN),
            ("RUSTERPRET_CACHE", through.as_str()),
        ],
    );
    assert_eq!(live.get("/").body, "1", "{}", live.told());
    assert!(
        fs::read_dir(&cache)
            .expect("the cache folder outside")
            .flatten()
            .any(|entry| entry.path().join("crates").is_dir()),
        "the dependencies were not prepared in the folder outside"
    );
}

#[test]
fn while_the_interface_is_on_a_cache_folder_another_server_makes_during_the_check_does_not_stop_the_start()
 {
    let project = Project::copied("crate-cache-raced");
    project.warmed();
    let gate = Gate::open();
    let apart = project.directory.join("apart");
    let first = fs::canonicalize(&project.directory)
        .expect("the folder of the test")
        .join("apart");
    let shown = apart.join("cache").display().to_string();
    let settings = [
        ("RUSTERPRET_TOKEN", Live::TOKEN),
        ("RUSTERPRET_CACHE", shown.as_str()),
        ("RUSTERPRET_GATE", gate.address.as_str()),
        ("RUSTERPRET_GATE_STARTS", "1"),
    ];
    let live = thread::scope(|scope| {
        let started = scope.spawn(|| project.serve(&["--api"], &settings));
        let held = gate.any();
        assert_eq!(held.page, format!("start {}", first.display()));
        assert!(
            !apart.exists(),
            "the check looked after the folder was made"
        );
        Project::mirror(&apart);
        held.release();
        while !started.is_finished() {
            if let Some(later) = gate.within(Duration::from_millis(20)) {
                assert!(!later.page.starts_with("start "), "{}", later.page);
                later.release();
            }
        }
        started.join().expect("the server starts")
    });
    let reply = gate.waved(|| live.get("/"));
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
}

#[test]
fn while_the_interface_is_on_a_cache_path_through_a_folder_a_program_can_change_is_refused_at_the_start()
 {
    let project = Project::copied("crate-cache-passage");
    let site = &project.site;
    let outside = project.directory.join("outside");
    fs::create_dir_all(site.join("vis")).expect("a visible folder");
    fs::create_dir_all(&outside).expect("a folder outside");
    std::os::unix::fs::symlink(&outside, site.join("vis/out")).expect("a link below a folder");
    std::os::unix::fs::symlink(&outside, site.join("rooted")).expect("a link in the folder");
    let real = fs::canonicalize(&outside).expect("the folder outside");
    let seen = fs::canonicalize(site).expect("the served folder");
    let beside = project.directory.join("beside");
    fs::create_dir_all(&beside).expect("a folder beside the served folder");
    std::os::unix::fs::symlink(site.join("vis/out"), beside.join("link"))
        .expect("a link outside to a link in a visible folder");
    std::os::unix::fs::symlink("vis/out", site.join(".c"))
        .expect("a link with a dot to a link in a visible folder");
    std::os::unix::fs::symlink("second", beside.join("first")).expect("the first link of a chain");
    std::os::unix::fs::symlink(site.join("vis/out"), beside.join("second"))
        .expect("the second link of a chain");
    for (written, through, leads) in [
        (
            site.join("vis/out/rusterpret"),
            "vis",
            real.join("rusterpret"),
        ),
        (
            site.join("rooted/rusterpret"),
            "rooted",
            real.join("rusterpret"),
        ),
        (site.join("rooted"), "rooted", real.clone()),
        (
            site.join("vis/../.cache/rusterpret"),
            "vis",
            seen.join(".cache/rusterpret"),
        ),
        (
            beside.join("link/rusterpret"),
            "vis",
            real.join("rusterpret"),
        ),
        (site.join(".c/rusterpret"), "vis", real.join("rusterpret")),
        (
            beside.join("first/rusterpret"),
            "vis",
            real.join("rusterpret"),
        ),
    ] {
        let written = written.display().to_string();
        let (code, error) = Project::unstarted(site, Path::new(&written));
        assert_eq!(code, Some(2), "{written}: {error}");
        let passage = format!(
            "leads through {}, which lies in the part of the served folder",
            seen.join(through).display()
        );
        assert!(error.contains(&passage), "{written}: {error}");
        let advice = format!(
            "Set RUSTERPRET_CACHE to the folder the path leads to: {}",
            leads.display()
        );
        assert!(error.trim_end().ends_with(&advice), "{written}: {error}");
    }
    std::os::unix::fs::symlink("round", beside.join("around")).expect("a link of a circle");
    std::os::unix::fs::symlink("around", beside.join("round")).expect("the other link of it");
    let (code, error) = Project::unstarted(site, &beside.join("around/rusterpret"));
    assert_eq!(code, Some(2), "{error}");
    assert!(
        error.contains("does not end") && error.contains("links that lead to each other"),
        "{error}"
    );
    assert_eq!(
        fs::read_dir(&outside).expect("the folder outside").count(),
        0,
        "the cache was made in the folder outside"
    );
    assert!(
        !site.join(".cache").exists(),
        "the cache was made below the served folder"
    );
    let _ = fs::remove_dir_all(&project.directory);
}

#[test]
fn a_folder_swapped_on_the_written_path_of_the_cache_after_the_start_does_not_move_the_cache() {
    let project = Project::copied("crate-cache-kept");
    project.warmed();
    let apart = project.directory.join("apart");
    let kept = project.directory.join("kept");
    fs::create_dir_all(&apart).expect("a folder on the written path");
    let cache = Project::mirror(&kept);
    std::os::unix::fs::symlink(&kept, apart.join("link")).expect("a link on the written path");
    let written = apart.join("link/cache").display().to_string();
    let live = project.serve(
        &["--api"],
        &[
            ("RUSTERPRET_TOKEN", Live::TOKEN),
            ("RUSTERPRET_CACHE", written.as_str()),
        ],
    );
    assert_eq!(live.get("/").body, "1", "{}", live.told());
    fs::rename(&apart, project.directory.join("moved")).expect("the folder is moved away");
    fs::create_dir_all(apart.join("link")).expect("another folder in its place");
    fs::write(
        project.site.join("index.rs"),
        Project::origin("index-two.rs"),
    )
    .expect("the changed page");
    let changed = live.get("/");
    assert_eq!(
        (changed.status, changed.body.as_str()),
        (200, "3"),
        "{}",
        live.told()
    );
    project.manifest(&format!("{}\n# changed\n", Project::origin("Cargo.toml")));
    let again = live.get("/");
    assert_eq!(
        (again.status, again.body.as_str()),
        (200, "3"),
        "{}",
        live.told()
    );
    Live::put(&project.directory.join("Cargo.toml"), b"broken\n");
    project.manifest(&format!("{}\n# again\n", Project::origin("Cargo.toml")));
    let failed = live.get("/");
    assert_eq!(failed.status, 500, "{}", failed.body);
    let (mut folders, mut messages) = (vec![cache.clone()], 0);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => folders.push(entry.path()),
                _ => messages += usize::from(entry.file_name() == "message-of-cargo.txt"),
            }
        }
    }
    assert_eq!(
        messages, 1,
        "the message of cargo is in the cache folder the start checked"
    );
    assert_eq!(
        fs::read_dir(apart.join("link"))
            .expect("the folder put in the place of the link")
            .count(),
        0,
        "the cache moved to the folder that was put in its place"
    );
}

#[test]
fn while_the_interface_is_on_a_cache_path_the_system_cannot_follow_is_answered_with_the_error_of_the_system()
 {
    let project = Project::copied("crate-cache-barred");
    let file = project.directory.join("file");
    fs::write(&file, "a file on the way\n").expect("a file on the way");
    let locked = project.directory.join("locked");
    fs::create_dir_all(&locked).expect("a folder");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("a locked folder");
    for (cache, named) in [
        (file.join("cache"), "Not a directory"),
        (locked.join("cache"), "Permission denied"),
    ] {
        let (code, error) = Project::unstarted(&project.site, &cache);
        assert_eq!(code, Some(1), "{error}");
        assert!(error.contains("cannot be followed"), "{error}");
        assert!(error.contains(named), "{error}");
        assert!(!error.contains("a link on its way"), "{error}");
    }
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("an open folder");
    let _ = fs::remove_dir_all(&project.directory);
}

#[test]
fn while_the_interface_is_on_a_refusal_names_no_package_reached_through_a_link_that_leads_outside()
{
    let project = Project::copied("crate-named-linked");
    let outside = project.directory.join("scripted");
    Live::put(
        &outside.join("Cargo.toml"),
        b"[package]\nname = \"secret-name\"\nversion = \"9.9.9\"\nedition = \"2021\"\n",
    );
    Live::put(
        &outside.join("build.rs"),
        b"fn main() {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the build script outside ran\");\n    }\n}\n",
    );
    Live::put(&outside.join("src/lib.rs"), b"");
    fs::create_dir_all(project.site.join("inner")).expect("a folder of the project");
    std::os::unix::fs::symlink(&outside, project.site.join("inner/linked"))
        .expect("a link that leads outside");
    project.manifest(&format!(
        "{}secret-name = {{ path = \"inner/linked\" }}\n",
        Project::origin("Cargo.toml")
    ));
    project.locked();
    let live = project.serve(&["--api"], &Project::TOKEN);
    project.refused(&live, "a path dependency leads outside the served folder");
    let reply = live.get("/");
    for kept in ["secret-name", "9.9.9", "build script"] {
        assert!(!reply.body.contains(kept), "{kept}\n{}", reply.body);
    }
    let logged = live.api("log", "{}");
    assert!(!logged.body.contains("secret-name"), "{}", logged.body);
}

#[test]
fn while_the_interface_is_on_a_refusal_names_no_package_of_a_local_library_inside_the_served_folder()
 {
    let project = Project::lay(
        "crate-named-inside",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"inside-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nsecret-inside = { path = \"local\" }\n",
            ),
            ("index.rs", "pub fn run() -> i32 {\n    1\n}\n"),
            (
                "local/Cargo.toml",
                "[package]\nname = \"secret-inside\"\nversion = \"7.7.7\"\nedition = \"2021\"\n",
            ),
            (
                "local/build.rs",
                "fn main() {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the build script inside ran\");\n    }\n}\n",
            ),
            ("local/src/lib.rs", ""),
        ],
    );
    project.locked();
    let live = project.serve(&["--api"], &Project::TOKEN);
    project.refused(
        &live,
        "a local library has a build script, which cargo would run natively",
    );
    let reply = live.get("/");
    for kept in ["secret-inside", "7.7.7"] {
        assert!(!reply.body.contains(kept), "{kept}\n{}", reply.body);
    }
    let logged = live.api("log", "{}");
    assert!(!logged.body.contains("secret-inside"), "{}", logged.body);
}

#[test]
fn a_link_that_leads_outside_after_it_or_its_folder_was_moved_is_refused_at_every_access() {
    let secret = "SECRET-BEHIND-A-MOVED-LINK";
    let live = Live::interface("moved-links", &[("index.rs", Live::DOUBLED)]);
    for folder in ["a/b", "a/c3", "a/c4"] {
        fs::create_dir_all(live.site(folder)).expect("a folder of the site");
    }
    let victim = live.directory.join("victim");
    Live::put(&victim.join("secret.txt"), format!("{secret}\n").as_bytes());
    Live::put(
        &victim.join("module.rs"),
        format!("pub fn value() -> i32 {{\n    7\n}}\n// {secret}\n").as_bytes(),
    );
    let count = std::cell::Cell::new(0);
    let source = |text: &str| {
        count.set(count.get() + 1);
        let name = format!("step{}", count.get());
        let written = live.api(
            "write",
            &format!(
                "{{\"file\":\"{name}.rs\",\"content\":{}}}",
                Wire::quoted(text)
            ),
        );
        assert_eq!(written.status, 200, "{}", written.body);
        live.get(&format!("/{name}"))
    };
    let page = |expression: &str| {
        source(&format!(
            "use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {expression})\n}}\n"
        ))
    };
    let done = |reply: Reply, what: &str| {
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, "Ok(())"),
            "{what}"
        );
    };
    for place in ["a/b/l1", "a/b/l2", "a/c3/l3", "a/c4/l4"] {
        let refused = page(&format!(
            "std::os::unix::fs::symlink(\"../../victim\", \"{place}\")"
        ));
        assert_eq!(
            (refused.status, refused.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{place}: {}",
            refused.body
        );
        assert!(fs::symlink_metadata(live.site(place)).is_err(), "{place}");
        std::os::unix::fs::symlink("../../victim", live.site(place))
            .expect("a link of the developer");
        assert!(
            fs::canonicalize(live.site(place)).is_err(),
            "{place} leads into the served folder, to a name that is not there"
        );
    }
    done(
        page("fs::rename(\"a/b/l1\", \"a/l1\")"),
        "a page moves the link itself",
    );
    let refused = live.api("move", r#"{"from":"a/b/l2","to":"a/l2"}"#);
    assert_eq!(refused.status, 400, "{}", refused.body);
    assert!(
        refused.body.contains("`move` moves no links"),
        "{}",
        refused.body
    );
    done(
        page("fs::rename(\"a/c3\", \"c3\")"),
        "a page moves the folder that holds the link",
    );
    let moved = live.api("move", r#"{"from":"a/c4","to":"c4"}"#);
    assert_eq!(moved.status, 200, "{}", moved.body);
    let outside = fs::canonicalize(&victim).expect("the folder outside");
    for link in ["a/l1", "c3/l3", "c4/l4"] {
        assert_eq!(
            fs::canonicalize(live.site(link)).expect("where the link leads"),
            outside,
            "{link} leads outside after the move"
        );
        let (file, module) = (format!("{link}/secret.txt"), format!("{link}/module.rs"));
        for (operation, arguments) in [
            ("read", format!("{{\"file\":\"{file}\"}}")),
            (
                "write",
                format!("{{\"file\":\"{link}/planted.txt\",\"content\":\"planted\"}}"),
            ),
            (
                "write",
                format!("{{\"file\":\"{file}\",\"content\":\"overwritten\"}}"),
            ),
            (
                "move",
                format!("{{\"from\":\"{file}\",\"to\":\"stolen.txt\"}}"),
            ),
            ("remove", format!("{{\"file\":\"{file}\"}}")),
        ] {
            let reply = live.api(operation, &arguments);
            assert_eq!(reply.status, 403, "{operation} {arguments}: {}", reply.body);
            assert!(!reply.body.contains(secret), "{operation} {arguments}");
        }
        let asked = live.api("get", &format!("{{\"address\":\"/{file}\"}}"));
        assert_eq!(asked.status, 200, "{}", asked.body);
        assert!(asked.body.contains("\"status\":404"), "{}", asked.body);
        assert!(!asked.body.contains(secret), "{}", asked.body);
        let direct = live.get(&format!("/{file}"));
        assert_eq!(direct.status, 404, "{}", direct.body);
        for expression in [
            format!("fs::read_to_string(\"{file}\")"),
            format!("fs::write(\"{link}/planted-at-runtime.txt\", \"x\")"),
            format!("fs::read_dir(\"{link}\").map(|entries| entries.count())"),
            format!("fs::canonicalize(\"{link}\")"),
        ] {
            let reply = page(&expression);
            assert_eq!(reply.status, 501, "{expression}: {}", reply.body);
            assert!(
                reply.body.contains("which lies outside the served folder"),
                "{expression}: {}",
                reply.body
            );
            assert!(!reply.body.contains(secret), "{expression}");
        }
        for text in [
            format!("pub fn run() -> String {{\n    String::from(include_str!(\"{file}\"))\n}}\n"),
            format!(
                "#[path = \"{module}\"]\nmod taken;\n\npub fn run() -> i32 {{\n    taken::value()\n}}\n"
            ),
        ] {
            let reply = source(&text);
            assert_eq!(reply.status, 500, "{text}: {}", reply.body);
            assert!(!reply.body.contains(secret), "{text}");
        }
    }
    assert_eq!(
        fs::read_to_string(victim.join("secret.txt")).expect("the file outside"),
        format!("{secret}\n")
    );
    let mut left: Vec<String> = fs::read_dir(&victim)
        .expect("the folder outside")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["module.rs", "secret.txt"]);
    assert!(!live.site("stolen.txt").exists());
}

#[test]
fn while_the_interface_is_on_a_served_folder_inside_the_cache_folder_is_refused_at_the_start() {
    let directory = Live::directory("crate-served-inside");
    let cache = directory.join("cache");
    let site = cache.join("served");
    Live::put(&site.join("index.rs"), b"pub fn run() -> i32 {\n    1\n}\n");
    let (code, error) = Project::unstarted(&site, &cache);
    assert_eq!(code, Some(2), "{error}");
    assert!(error.contains("lies inside the cache folder"), "{error}");
    let made: Vec<String> = fs::read_dir(&cache)
        .expect("the cache folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(made, ["served"], "nothing was prepared in the cache folder");
    let _ = fs::remove_dir_all(&directory);
}

#[test]
fn while_the_interface_is_on_a_refusal_names_no_package_of_a_path_outside_the_served_folder() {
    let project = Project::copied("crate-named-outside");
    let outside = project.directory.join("scripted");
    Live::put(
        &outside.join("Cargo.toml"),
        b"[package]\nname = \"secret-name\"\nversion = \"9.9.9\"\nedition = \"2021\"\n",
    );
    Live::put(
        &outside.join("build.rs"),
        b"fn main() {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the build script outside ran\");\n    }\n}\n",
    );
    Live::put(&outside.join("src/lib.rs"), b"");
    project.manifest(&format!(
        "{}secret-name = {{ path = {:?} }}\n",
        Project::origin("Cargo.toml"),
        outside.display().to_string()
    ));
    project.locked();
    let live = project.serve(&["--api"], &Project::TOKEN);
    project.refused(&live, "a path dependency leads outside the served folder");
    let reply = live.get("/");
    for kept in ["secret-name", "9.9.9", "build script"] {
        assert!(!reply.body.contains(kept), "{kept}\n{}", reply.body);
    }
    let logged = live.api("log", "{}");
    assert!(!logged.body.contains("secret-name"), "{}", logged.body);
}

#[test]
fn a_cache_folder_below_a_workspace_is_named_and_the_answer_hides_its_paths() {
    let project = Project::copied("crate-cache-workspace");
    let above = project.directory.join("workspace");
    Live::put(&above.join("Cargo.toml"), b"[workspace]\n");
    let cache = project.cache_below(&above);
    let shown = cache.display().to_string();
    let live = project.serve(
        &["--api"],
        &[
            ("RUSTERPRET_TOKEN", Live::TOKEN),
            ("RUSTERPRET_CACHE", shown.as_str()),
        ],
    );
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("Set RUSTERPRET_CACHE"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("<copy>"), "{}", reply.body);
    assert!(!reply.body.contains(&shown), "{}", reply.body);
    assert!(
        !reply.body.contains(&project.home.display().to_string()),
        "{}",
        reply.body
    );
    assert!(live.told().contains(&shown), "{}", live.told());
    let logged = live.api("log", "{}");
    assert_eq!(logged.status, 200, "{}", logged.body);
    assert!(!logged.body.contains(&shown), "{}", logged.body);
    assert!(
        logged.body.contains("The message of cargo is in <cache>/"),
        "{}",
        logged.body
    );
}

#[test]
fn while_the_interface_is_on_a_message_of_cargo_quoting_a_file_outside_reaches_neither_the_answer_nor_the_log()
 {
    let secret = "SECRET-VALUE-123";
    let open = |name: &str, options: &[&str], table: &str| {
        let project = Project::copied(name);
        let elsewhere = project.directory.join("elsewhere");
        Live::put(
            &elsewhere.join("Cargo.toml"),
            format!("secret line = \"{secret}\"\nbroken\n").as_bytes(),
        );
        project.manifest(&format!(
            "{}\n{table}elsewhere = {{ path = {:?} }}\n",
            Project::origin("Cargo.toml"),
            elsewhere.display().to_string()
        ));
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        (project, live, reply)
    };
    for (name, options) in [
        ("crate-unread-plain", &[][..]),
        ("crate-unread-interface", &["--api"][..]),
    ] {
        let (project, live, reply) = open(name, options, "");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name}: {}",
            reply.body
        );
        assert!(
            reply
                .body
                .contains("a path dependency leads outside the served folder"),
            "{name}: {}",
            reply.body
        );
        assert!(!reply.body.contains(secret), "{name}: {}", reply.body);
        assert!(!live.told().contains(secret), "{name}: {}", live.told());
        assert!(
            !project.said().contains(secret),
            "{name}: cargo read the manifest of a path dependency outside"
        );
    }
    for (name, options) in [
        ("crate-patched-plain", &[][..]),
        ("crate-patched-interface", &["--api"][..]),
    ] {
        for table in [
            "[patch.crates-io]\n",
            "[ \"p\\u0061tch\" . crates-io ]\n",
            "[replace]\n\"strsim:0.11.1\" = { path = \"/nonexistent/strsim\" }\n\n[package.metadata.kept]\n",
        ] {
            let (project, live, reply) = open(name, options, table);
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (501, "unsupported"),
                "{name} {table}: {}",
                reply.body
            );
            assert!(
                reply
                    .body
                    .contains("a package that [patch] or [replace] takes from another place"),
                "{name} {table}: {}",
                reply.body
            );
            assert!(!reply.body.contains(secret), "{name}: {}", reply.body);
            assert!(!live.told().contains(secret), "{name}: {}", live.told());
            assert!(
                !project.said().contains(secret),
                "{name} {table}: cargo read the manifest that the table names outside"
            );
        }
    }
    let above = |name: &str, options: &[&str]| {
        let project = Project::copied(name);
        Live::put(
            &project.directory.join("Cargo.toml"),
            format!("secret line = \"{secret}\"\nbroken\n").as_bytes(),
        );
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        (project, live, reply)
    };
    let (plain, plain_live, shown) = above("crate-quoted-plain", &[]);
    assert!(
        shown.body.contains(secret),
        "the control: without the interface the message of cargo is the answer\n{}",
        shown.body
    );
    drop(plain_live);
    drop(plain);
    let (project, live, reply) = above("crate-quoted-interface", &["--api"]);
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains(secret), "{}", reply.body);
    assert!(
        reply
            .body
            .contains("a Cargo.toml in a folder above the project cannot be read"),
        "{}",
        reply.body
    );
    let logged = live.api("log", "{}");
    assert_eq!(logged.status, 200, "{}", logged.body);
    assert!(!logged.body.contains(secret), "{}", logged.body);
    assert!(!live.told().contains(secret), "{}", live.told());
    let kept = fs::read_dir(Live::CACHE)
        .expect("the cache of the tests")
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(env!("CARGO_PKG_VERSION"))
        })
        .map(|entry| entry.path().join("crates"))
        .flat_map(|crates| fs::read_dir(crates).into_iter().flatten().flatten())
        .map(|entry| entry.path().join("message-of-cargo.txt"))
        .filter_map(|file| fs::read_to_string(file).ok())
        .any(|message| {
            message.contains(secret) && message.contains(&project.site.display().to_string())
        });
    assert!(
        kept,
        "the developer finds the message of cargo in the cache folder"
    );
}

struct Warned;

impl Warned {
    const FIRST: &'static str = "pub fn run(x: i32) -> i32 {\n    let unused = 5;\n    x * 2\n}\n";
    const SECOND: &'static str = "mod helper;\n\npub fn run(x: i32) -> i32 {\n    let spare = 1;\n    let mut kept = x;\n    helper::twice(kept)\n}\n";
    const HELPER: &'static str = "pub fn twice(x: i32) -> i32 {\n    let idle = 0;\n    x * 2\n}\n";
    const BROKEN: &'static str =
        "pub fn run(x: i32) -> i32 {\n    let unused = 5;\n    let y: i32 = \"2\";\n    x * y\n}\n";
    const LIBRARY: &'static str =
        "pub fn run() -> i32 {\n    let s = String::from(1, 2);\n    3\n}\n";
    const EVALUATED: &'static str = "pub fn run(x: i32) -> i32 {\n    let left = x;\n    7\n}\n";
    const BROKEN_TEXT: &'static str = "rusterpret: broken.rs does not compile.\n\nerror[E0308]: mismatched types\n --> broken.rs:3:18\n  |\n3 |     let y: i32 = \"2\";\n  |            ---   ^^^ expected `i32`, found `&str`\n  |            |\n  |            expected due to this\n\nerror: aborting due to 1 previous error\n\nFor more information about this error, try `rustc --explain E0308`.\n";
    const WARNED_TEXT: &'static str = "warning: unused variable: `unused`\n --> index.rs:2:9\n  |\n2 |     let unused = 5;\n  |         ^^^^^^ help: if this is intentional, prefix it with an underscore: `_unused`\n  |\n  = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default\n\nwarning: 1 warning emitted";
    const LIMIT: usize = 1_000;
    const FLAGS: [&'static str; 14] = [
        "--edition",
        "2024",
        "-C",
        "overflow-checks=on",
        "-C",
        "debug-assertions=on",
        "-Z",
        "trim-diagnostic-paths=no",
        "--crate-type=lib",
        "--crate-name=rusterpret_source",
        "--error-format=json",
        "--emit=metadata",
        "--out-dir",
        "out",
    ];

    fn said(value: Option<&Parsed>) -> String {
        match value {
            Some(Parsed::Text(text)) => text.clone(),
            Some(Parsed::Number(number)) => number.clone(),
            Some(Parsed::Object(_)) => Self::said(value.and_then(|code| code.find("code"))),
            _ => String::from("-"),
        }
    }

    fn line(level: &str, code: String, place: String, message: &str, notes: &[Parsed]) -> String {
        let notes: Vec<String> = notes
            .iter()
            .map(|note| {
                format!(
                    "{}: {}",
                    note.get("level").text(),
                    note.get("message").text()
                )
            })
            .filter(|note| !note.ends_with(") on by default"))
            .collect();
        format!("{level} {code} {place} {message} [{}]", notes.join(" | "))
    }

    fn native(folder: &std::path::Path, files: &[(&str, &str)], page: &str) -> Vec<String> {
        for (name, content) in files {
            Live::put(&folder.join(name), content.as_bytes());
        }
        let mut compiler = Command::new("rustc");
        for (variable, _) in std::env::vars_os() {
            if variable.to_string_lossy().starts_with("CARGO_") {
                compiler.env_remove(&variable);
            }
        }
        let output = compiler
            .args(Self::FLAGS)
            .arg(page)
            .current_dir(folder)
            .output()
            .expect("rustc must run");
        let mut native: Vec<String> = String::from_utf8_lossy(&output.stderr)
            .lines()
            .map(Parsed::parse)
            .filter(|diagnostic| ["error", "warning"].contains(&diagnostic.get("level").text()))
            .filter_map(|diagnostic| {
                let primary = diagnostic
                    .get("spans")
                    .items()
                    .iter()
                    .find(|span| span.get("is_primary") == &Parsed::Flag(true));
                let code = Self::said(diagnostic.find("code"));
                if primary.is_none() && code == "-" {
                    return None;
                }
                let place = primary.map_or(String::from("-"), |span| {
                    format!(
                        "{}:{}:{}-{}:{}",
                        span.get("file_name").text(),
                        Self::said(span.find("line_start")),
                        Self::said(span.find("column_start")),
                        Self::said(span.find("line_end")),
                        Self::said(span.find("column_end"))
                    )
                });
                Some(Self::line(
                    diagnostic.get("level").text(),
                    code,
                    place,
                    diagnostic.get("message").text(),
                    diagnostic.get("children").items(),
                ))
            })
            .collect();
        native.sort();
        native
    }

    fn listed(diagnostics: &Parsed) -> Vec<String> {
        let mut listed: Vec<String> = diagnostics
            .get("items")
            .items()
            .iter()
            .map(|item| {
                let place = match item.find("file") {
                    Some(Parsed::Text(file)) => format!(
                        "{file}:{}:{}-{}:{}",
                        Self::said(item.find("line")),
                        Self::said(item.find("column")),
                        Self::said(item.find("end_line")),
                        Self::said(item.find("end_column"))
                    ),
                    _ => String::from("-"),
                };
                Self::line(
                    item.get("level").text(),
                    Self::said(item.find("code")),
                    place,
                    item.get("message").text(),
                    item.get("notes").items(),
                )
            })
            .collect();
        listed.sort();
        listed
    }

    fn strings(value: &Parsed, out: &mut Vec<String>) {
        match value {
            Parsed::Text(text) => out.push(text.clone()),
            Parsed::List(items) => items.iter().for_each(|item| Self::strings(item, out)),
            Parsed::Object(members) => members
                .iter()
                .for_each(|(_, member)| Self::strings(member, out)),
            _ => {}
        }
    }

    fn walked(
        way: &str,
        native: &std::path::Path,
        operated: &mut dyn FnMut(&str, &str) -> Parsed,
    ) -> Vec<String> {
        let page = r#"{"page":"/"}"#;
        let asked = r#"{"page":"/","arguments":{"x":21}}"#;
        let first = Self::native(
            &native.join("first"),
            &[("index.rs", Self::FIRST)],
            "index.rs",
        );
        let second = Self::native(
            &native.join("second"),
            &[("index.rs", Self::SECOND), ("helper.rs", Self::HELPER)],
            "index.rs",
        );
        let broken = Self::native(
            &native.join("broken"),
            &[("index.rs", Self::BROKEN)],
            "index.rs",
        );
        let library = Self::native(
            &native.join("library"),
            &[("library.rs", Self::LIBRARY)],
            "library.rs",
        );
        let evaluated = Self::native(
            &native.join("evaluated"),
            &[("evaluate.rs", Self::EVALUATED)],
            "evaluate.rs",
        );
        assert!(
            first.iter().any(|line| line.contains("unused_variables")),
            "{first:?}"
        );
        assert!(second.len() >= 3, "{second:?}");
        assert!(
            broken.iter().any(|line| line.contains("E0308")),
            "{broken:?}"
        );
        let mut transcript = Vec::new();

        let described = operated("describe", page);
        assert_eq!(
            described.get("state").text(),
            "ready",
            "{way}: {described:?}"
        );
        let version = described.get("version").clone();
        let diagnostics = described.get("diagnostics");
        assert_eq!(Self::listed(diagnostics), first, "{way}");
        assert_eq!(diagnostics.get("version"), &version, "{way}");
        assert_eq!(diagnostics.get("truncated"), &Parsed::Flag(false), "{way}");
        transcript.extend(Self::listed(diagnostics));
        for _ in 0..2 {
            let ran = operated("run", asked);
            assert_eq!(Self::said(ran.find("status")), "200", "{way}: {ran:?}");
            assert_eq!(ran.get("body").text(), "42", "{way}");
            let headers = ran.get("headers");
            assert_eq!(
                headers.get("X-Rusterpret-Prepared").text(),
                "reused",
                "{way}"
            );
            assert_eq!(
                headers.get("X-Rusterpret-Version").text(),
                Self::said(Some(&version)),
                "{way}"
            );
            assert_eq!(ran.get("diagnostics"), diagnostics, "{way}");
        }

        let helper = format!(
            "{{\"file\":\"helper.rs\",\"content\":{}}}",
            Wire::quoted(Self::HELPER)
        );
        operated("write", &helper);
        let changed = format!(
            "{{\"file\":\"index.rs\",\"content\":{}}}",
            Wire::quoted(Self::SECOND)
        );
        operated("write", &changed);
        let ran = operated("run", asked);
        assert_eq!(ran.get("body").text(), "42", "{way}: {ran:?}");
        let headers = ran.get("headers");
        assert_eq!(
            headers.get("X-Rusterpret-Prepared").text(),
            "fresh",
            "{way}"
        );
        let newer = ran.get("diagnostics");
        assert_eq!(Self::listed(newer), second, "{way}");
        assert_eq!(
            Self::said(newer.find("version")),
            headers.get("X-Rusterpret-Version").text(),
            "{way}"
        );
        assert_ne!(newer.get("version"), &version, "{way}");
        assert!(
            !Self::listed(newer)
                .iter()
                .any(|line| line.contains("`unused`")),
            "{way}: a warning about replaced source is given as current: {newer:?}"
        );
        transcript.extend(Self::listed(newer));
        let fetched = operated("get", r#"{"address":"/?x=21"}"#);
        assert_eq!(
            fetched.get("headers").get("X-Rusterpret-Prepared").text(),
            "reused",
            "{way}"
        );
        assert_eq!(fetched.get("diagnostics"), newer, "{way}");

        let failing = format!(
            "{{\"file\":\"index.rs\",\"content\":{}}}",
            Wire::quoted(Self::BROKEN)
        );
        operated("write", &failing);
        let described = operated("describe", page);
        assert_eq!(described.get("state").text(), "diagnostic", "{way}");
        let report = described.get("report").text().to_owned();
        assert!(
            report.starts_with("rusterpret: index.rs does not compile.\n\nerror[E0308]"),
            "{way}: {report}"
        );
        let failed = described.get("diagnostics");
        assert_eq!(Self::listed(failed), broken, "{way}");
        assert_eq!(failed.get("version"), described.get("version"), "{way}");
        transcript.extend(Self::listed(failed));
        let ran = operated("run", asked);
        assert_eq!(Self::said(ran.find("status")), "500", "{way}");
        assert_eq!(ran.get("body").text(), report, "{way}");
        assert_eq!(ran.get("diagnostics"), failed, "{way}");

        let written = format!(
            "{{\"file\":\"library.rs\",\"content\":{}}}",
            Wire::quoted(Self::LIBRARY)
        );
        operated("write", &written);
        let described = operated("describe", r#"{"page":"/library"}"#);
        assert_eq!(described.get("state").text(), "diagnostic", "{way}");
        let reported = described.get("report").text();
        let sysroot = Command::new("rustc")
            .args(["--print", "sysroot"])
            .output()
            .expect("rustc must run");
        let sysroot = String::from_utf8_lossy(&sysroot.stdout).trim().to_owned();
        assert!(reported.contains(&sysroot), "{way}: {reported}");
        let named = described.get("diagnostics");
        assert_eq!(Self::listed(named), library, "{way}");
        let mut strings = Vec::new();
        Self::strings(named, &mut strings);
        for text in &strings {
            assert!(!text.contains(&sysroot), "{way}: {text}");
            assert!(!text.contains(Live::CACHE), "{way}: {text}");
            assert!(!text.contains("pub const trait From"), "{way}: {text}");
            assert!(!text.starts_with('/'), "{way}: {text}");
        }
        transcript.extend(Self::listed(named));

        let source = format!(
            "{{\"source\":{},\"arguments\":{{\"x\":2}}}}",
            Wire::quoted(Self::EVALUATED)
        );
        let evaluation = operated("evaluate", &source);
        assert_eq!(evaluation.get("body").text(), "7", "{way}: {evaluation:?}");
        let noticed = evaluation.get("diagnostics");
        assert_eq!(noticed.find("version"), None, "{way}");
        assert_eq!(Self::listed(noticed), evaluated, "{way}");
        transcript.extend(Self::listed(noticed));
        transcript
    }

    fn many(count: usize) -> String {
        let mut page = String::from("pub fn run() -> i32 {\n");
        for index in 0..count {
            page.push_str(&format!("    let unused{index} = {index};\n"));
        }
        page.push_str("    1\n}\n");
        page
    }
}

#[test]
fn warnings_and_diagnostics_reach_every_way_as_data_with_the_version_they_belong_to() {
    let files = [("index.rs", Warned::FIRST)];
    let live = Live::interface("warned-api", &files);
    let native = live.directory.join("native");
    let through_api = Warned::walked("api", &native, &mut |operation, arguments| {
        let reply = live.api(operation, arguments);
        assert_eq!(reply.status, 200, "{operation}: {}", reply.body);
        Parsed::parse(&reply.body)
    });
    drop(live);

    let live = Live::interface("warned-mcp-http", &files);
    let native = live.directory.join("native");
    let mut id = 0;
    let over_http = Warned::walked("mcp over http", &native, &mut |tool, arguments| {
        id += 1;
        let reply = live.mcp(
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", tool),
            ],
            &Wire::call(id, tool, arguments, true),
        );
        assert_eq!(reply.status, 200, "{tool}: {}", reply.body);
        Parsed::parse(&Wire::returned(&reply.body))
    });
    drop(live);

    let mut pipe = Pipe::open("warned-mcp-stdio", &files);
    let native = pipe.site.with_file_name("native");
    let over_stdio = Warned::walked("mcp over stdio", &native, &mut |tool, arguments| {
        Effects::answered(&mut pipe, tool, arguments)
    });
    assert_eq!(through_api, over_http);
    assert_eq!(through_api, over_stdio);
}

#[test]
fn the_text_of_a_diagnostic_and_of_a_warning_stays_the_text_of_0_1_15() {
    let live = Live::interface(
        "warned-text",
        &[("index.rs", Warned::FIRST), ("broken.rs", Warned::BROKEN)],
    );
    let page = live.get("/?x=2");
    assert_eq!((page.status, page.body.as_str()), (200, "4"));
    let broken = live.get("/broken?x=2");
    assert_eq!(broken.status, 500);
    assert_eq!(broken.body, Warned::BROKEN_TEXT);
    let ran = Parsed::parse(
        &live
            .api("run", r#"{"page":"/broken","arguments":{"x":2}}"#)
            .body,
    );
    assert_eq!(ran.get("body").text(), Warned::BROKEN_TEXT);
    let printed = format!("{}\n{}", live.told(), live.errors.shown());
    assert!(printed.contains(Warned::WARNED_TEXT), "{printed}");
}

#[test]
fn a_page_with_ten_thousand_warnings_gets_the_first_thousand_in_the_order_of_the_compiler() {
    let live = Live::interface("warned-many", &[("index.rs", &Warned::many(10_000))]);
    let reply = live.api("describe", r#"{"page":"/"}"#);
    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(reply.body.len() < 1024 * 1024, "{} bytes", reply.body.len());
    let described = Parsed::parse(&reply.body);
    assert_eq!(described.get("state").text(), "ready");
    let diagnostics = described.get("diagnostics");
    assert_eq!(diagnostics.get("truncated"), &Parsed::Flag(true));
    let items = diagnostics.get("items").items();
    let omitted: usize = Warned::said(diagnostics.find("omitted"))
        .parse()
        .expect("omitted");
    assert!(
        items.len() > 100 && items.len() <= Warned::LIMIT,
        "{}",
        items.len()
    );
    assert_eq!(items.len() + omitted, 10_000);
    for (index, item) in items.iter().enumerate() {
        assert_eq!(
            item.get("message").text(),
            format!("unused variable: `unused{index}`")
        );
        assert_eq!(Warned::said(item.find("line")), (index + 2).to_string());
    }
    let ran = live.api("run", r#"{"page":"/"}"#);
    assert!(ran.body.len() < 1024 * 1024, "{} bytes", ran.body.len());
    let ran = Parsed::parse(&ran.body);
    assert_eq!(ran.get("body").text(), "1");
    assert_eq!(ran.get("diagnostics"), diagnostics);
}

struct Entry;

impl Entry {
    const NAMED: &'static str = "pub fn run(name: String) -> String {\n    name\n}\n";
    const OPENING: &'static str = "the entry point must be `pub fn run` ";
    const SAID: [&'static str; 8] = [
        "bool",
        "&str",
        "Option<&str>",
        "String",
        "&'static str",
        "status: u16",
        "location: Option<String>",
        "body: String",
    ];

    fn rule(live: &Live) -> String {
        let refused = live.get("/named?name=Ada");
        assert_eq!(refused.status, 501, "{}", refused.body);
        let rule = refused
            .body
            .lines()
            .find_map(|line| {
                line.split_once(Self::OPENING)
                    .map(|(_, rule)| rule.to_owned())
            })
            .unwrap_or_else(|| panic!("no rule of the entry point in {}", refused.body));
        for said in Self::SAID {
            assert!(rule.contains(&format!("`{said}`")), "{rule}");
        }
        rule
    }

    fn described(tools: &[Parsed], name: &str, key: &str) -> String {
        tools
            .iter()
            .find(|tool| tool.get("name").text() == name)
            .unwrap_or_else(|| panic!("no tool {name}"))
            .get(key)
            .text()
            .to_owned()
    }

    fn prompted(reply: &Parsed) -> String {
        reply.get("result").get("messages").items()[0]
            .get("content")
            .get("text")
            .text()
            .to_owned()
    }
}

#[test]
fn the_types_of_the_parameters_of_a_page_reach_an_agent_before_its_first_page_through_every_way() {
    let files = [("index.rs", Live::DOUBLED), ("named.rs", Entry::NAMED)];
    let live = Live::interface("entry-rule", &files);
    let rule = Entry::rule(&live);
    let new_page = r#"{"name":"new-page","arguments":{"address":"/hello","purpose":"greet"}}"#;

    let token = format!("Bearer {}", Live::TOKEN);
    let index = live.send(
        format!(
            "GET /.rusterpret/api HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    assert_eq!(index.status, 200, "{}", index.body);
    let operations = Parsed::parse(&index.body);
    let operations = operations.get("operations").items();
    for name in ["describe", "run"] {
        let summary = Entry::described(operations, name, "description");
        assert!(summary.contains(&rule), "api {name}: {summary}");
    }

    let discovered = live.mcp(
        &[Wire::VERSION, ("Mcp-Method", "server/discover")],
        &format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"server/discover\",\"params\":{{{}}}}}",
            Wire::META
        ),
    );
    let instructions = Parsed::parse(&discovered.body);
    let instructions = instructions.get("result").get("instructions").text();
    assert!(
        instructions.contains(&rule),
        "mcp over http: {instructions}"
    );
    let listed = live.mcp(
        &[Wire::VERSION, ("Mcp-Method", "tools/list")],
        &format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{{{}}}}}",
            Wire::META
        ),
    );
    let listed = Parsed::parse(&listed.body);
    for name in ["describe", "run"] {
        let summary = Entry::described(
            listed.get("result").get("tools").items(),
            name,
            "description",
        );
        assert!(summary.contains(&rule), "mcp over http {name}: {summary}");
    }
    let prompted = live.mcp(
        &[
            Wire::VERSION,
            ("Mcp-Method", "prompts/get"),
            ("Mcp-Name", "new-page"),
        ],
        &format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"prompts/get\",\"params\":{},{}}}}}",
            &new_page[..new_page.len() - 1],
            Wire::META
        ),
    );
    let text = Entry::prompted(&Parsed::parse(&prompted.body));
    assert!(text.contains(&rule), "mcp over http new-page: {text}");

    let mut pipe = Pipe::open("entry-rule-stdio", &files);
    let started = Parsed::parse(&pipe.ask(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
    ));
    let instructions = started.get("result").get("instructions").text();
    assert!(
        instructions.contains(&rule),
        "mcp over stdio: {instructions}"
    );
    let listed = Parsed::parse(&pipe.ask(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#));
    for name in ["describe", "run"] {
        let summary = Entry::described(
            listed.get("result").get("tools").items(),
            name,
            "description",
        );
        assert!(summary.contains(&rule), "mcp over stdio {name}: {summary}");
    }
    let text = Entry::prompted(&Parsed::parse(&pipe.ask(&format!(
        r#"{{"jsonrpc":"2.0","id":3,"method":"prompts/get","params":{new_page}}}"#
    ))));
    assert!(text.contains(&rule), "mcp over stdio new-page: {text}");
}

#[test]
fn a_link_a_page_makes_holds_no_parent_so_that_no_move_turns_it_outward() {
    let secret = "SECRET-BEYOND-A-LINK-OF-THE-DEVELOPER";
    let live = Live::interface("parent-links", &[("index.rs", Live::DOUBLED)]);
    for folder in ["a/b/x", "a/b/y", "c"] {
        fs::create_dir_all(live.site(folder)).expect("a folder of the site");
    }
    fs::write(live.site("c/x.txt"), "innen").expect("a file of the site");
    Live::put(
        &live.directory.join("c/x.txt"),
        format!("{secret}\n").as_bytes(),
    );
    let count = std::cell::Cell::new(0);
    let page = |expression: &str| {
        count.set(count.get() + 1);
        let name = format!("step{}", count.get());
        let text = format!(
            "use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {expression})\n}}\n"
        );
        let written = live.api(
            "write",
            &format!(
                "{{\"file\":\"{name}.rs\",\"content\":{}}}",
                Wire::quoted(&text)
            ),
        );
        assert_eq!(written.status, 200, "{}", written.body);
        live.get(&format!("/{name}"))
    };
    for target in [
        "x/../y",
        "./..",
        "..",
        "x/..",
        "missing/../..",
        "x//..//y",
        "x///..",
        ".//../b",
    ] {
        let _ = fs::remove_file(live.site("a/b/l"));
        let reply = page(&format!(
            "std::os::unix::fs::symlink({target:?}, \"a/b/l\")"
        ));
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{target}: {}",
            reply.body
        );
        assert!(
            reply
                .body
                .contains(&format!("a link to {target:?} with `..` in its target")),
            "{target}: {}",
            reply.body
        );
        assert!(
            fs::symlink_metadata(live.site("a/b/l")).is_err(),
            "{target}: no link is made"
        );
    }
    for (target, link) in [
        ("y..", "a/b/dots"),
        ("x/y..", "a/b/named"),
        ("x/y", "a/b/down"),
    ] {
        let reply = page(&format!("std::os::unix::fs::symlink({target:?}, {link:?})"));
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, "Ok(())"),
            "{target}"
        );
        assert_eq!(
            fs::read_link(live.site(link)).expect("the link the page made"),
            Path::new(target)
        );
    }

    std::os::unix::fs::symlink("../../c", live.site("a/b/d")).expect("a link of the developer");
    let made = page("std::os::unix::fs::symlink(\"d/x.txt\", \"a/b/p\")");
    assert_eq!((made.status, made.body.as_str()), (200, "Ok(())"));
    let made = page("std::os::unix::fs::symlink(\"a/b/d/x.txt\", \"p\")");
    assert_eq!((made.status, made.body.as_str()), (200, "Ok(())"));
    let read = page("fs::read_to_string(\"a/b/p\")");
    assert_eq!((read.status, read.body.as_str()), (200, "Ok(\"innen\")"));
    let moved = page("fs::rename(\"a/b\", \"b\")");
    assert_eq!((moved.status, moved.body.as_str()), (200, "Ok(())"));
    assert_eq!(
        fs::canonicalize(live.site("b/p")).expect("where the link leads now"),
        fs::canonicalize(live.directory.join("c/x.txt")).expect("the file outside")
    );
    for (operation, arguments) in [
        ("read", r#"{"file":"b/p"}"#),
        ("write", r#"{"file":"b/p","content":"overwritten"}"#),
        ("move", r#"{"from":"b/p","to":"stolen.txt"}"#),
    ] {
        let reply = live.api(operation, arguments);
        assert!(
            [400, 403].contains(&reply.status),
            "{operation}: {} {}",
            reply.status,
            reply.body
        );
        assert!(!reply.body.contains(secret), "{operation}");
    }
    let direct = live.get("/b/p");
    assert_eq!(direct.status, 404, "{}", direct.body);
    assert!(!direct.body.contains(secret));
    let through = page("fs::read_to_string(\"b/p\")");
    assert_eq!(through.status, 501, "{}", through.body);
    assert!(
        through
            .body
            .contains("which lies outside the served folder"),
        "{}",
        through.body
    );
    assert!(!through.body.contains(secret));
    let dangling = page("fs::read_to_string(\"p\")");
    assert!(!dangling.body.contains(secret), "{}", dangling.body);
    assert!(
        dangling.body.contains("NotFound") || dangling.status == 501,
        "{} {}",
        dangling.status,
        dangling.body
    );
    assert_eq!(
        fs::read_to_string(live.directory.join("c/x.txt")).expect("the file outside"),
        format!("{secret}\n")
    );
    assert!(!live.site("stolen.txt").exists());
}

#[test]
fn a_request_that_shares_a_preparation_gets_its_diagnostics_and_its_version() {
    let gate = Gate::open();
    let live = Live::behind(
        "warned-shared",
        &[("index.rs", Warned::FIRST)],
        &gate,
        &["--port", "0", "--api"],
    );
    let (first, second) = thread::scope(|scope| {
        let first = scope.spawn(|| live.api("run", r#"{"page":"/","arguments":{"x":1}}"#));
        let held = gate.next("index.rs");
        let second = scope.spawn(|| live.api("run", r#"{"page":"/","arguments":{"x":2}}"#));
        live.logged("index.rs waits for the preparation of version 1");
        held.release();
        (
            first.join().expect("the first request"),
            second.join().expect("the second request"),
        )
    });
    let (first, second) = (Parsed::parse(&first.body), Parsed::parse(&second.body));
    let mut kinds = [&first, &second].map(|answer| {
        answer
            .get("headers")
            .get("X-Rusterpret-Prepared")
            .text()
            .to_owned()
    });
    kinds.sort();
    assert_eq!(kinds, ["fresh", "shared"]);
    let diagnostics = first.get("diagnostics");
    assert_eq!(second.get("diagnostics"), diagnostics);
    assert_eq!(Warned::said(diagnostics.find("version")), "1");
    let items = diagnostics.get("items").items();
    assert_eq!(items.len(), 1, "{diagnostics:?}");
    assert_eq!(items[0].get("code").text(), "unused_variables");
}

#[test]
fn a_hard_link_to_a_link_follows_the_rule_of_the_links_a_page_makes() {
    let live = Live::interface("hard-links", &[("index.rs", Live::DOUBLED)]);
    for folder in ["a/sub", "c"] {
        fs::create_dir_all(live.site(folder)).expect("a folder of the site");
    }
    fs::write(live.site("c/x.txt"), "innen").expect("a file of the site");
    fs::write(live.site("a/sub/x.txt"), "darunter").expect("a file of the site");
    let outside = live.directory.join("outside");
    Live::put(&outside.join("x.txt"), b"SECRET-BEHIND-A-HARD-LINK\n");
    std::os::unix::fs::symlink("../c", live.site("a/up")).expect("a link of the developer");
    std::os::unix::fs::symlink(&outside, live.site("a/out")).expect("a link of the developer");
    std::os::unix::fs::symlink("sub", live.site("a/plain")).expect("a link of the developer");
    let count = std::cell::Cell::new(0);
    let page = |expression: &str| {
        count.set(count.get() + 1);
        let name = format!("hard{}", count.get());
        let text = format!(
            "use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {expression})\n}}\n"
        );
        let written = live.api(
            "write",
            &format!(
                "{{\"file\":\"{name}.rs\",\"content\":{}}}",
                Wire::quoted(&text)
            ),
        );
        assert_eq!(written.status, 200, "{}", written.body);
        live.get(&format!("/{name}"))
    };
    let outward = page("fs::hard_link(\"a/up\", \"h\")");
    assert_eq!(
        (outward.status, outward.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        outward.body
    );
    assert!(
        outward
            .body
            .contains("which lies outside the served folder"),
        "{}",
        outward.body
    );
    assert!(
        fs::symlink_metadata(live.site("h")).is_err(),
        "no link is left"
    );
    let climbing = page("fs::hard_link(\"a/up\", \"a/h\")");
    assert_eq!(
        (climbing.status, climbing.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        climbing.body
    );
    assert!(
        climbing
            .body
            .contains("a link to \"../c\" with `..` in its target"),
        "{}",
        climbing.body
    );
    assert!(
        fs::symlink_metadata(live.site("a/h")).is_err(),
        "no link is left"
    );
    let out = page("fs::hard_link(\"a/out\", \"h2\")");
    assert_eq!(out.status, 501, "{}", out.body);
    assert!(
        out.body.contains("which lies outside the served folder"),
        "{}",
        out.body
    );
    assert!(!out.body.contains("SECRET"), "{}", out.body);
    assert!(
        fs::symlink_metadata(live.site("h2")).is_err(),
        "no link is left"
    );
    let plain = page("fs::hard_link(\"a/plain\", \"a/h3\")");
    assert_eq!((plain.status, plain.body.as_str()), (200, "Ok(())"));
    assert_eq!(
        fs::read_link(live.site("a/h3")).expect("the hard link of the link"),
        Path::new("sub")
    );
    let read = page("fs::read_to_string(\"a/h3/x.txt\")");
    assert_eq!((read.status, read.body.as_str()), (200, "Ok(\"darunter\")"));
    assert_eq!(
        fs::read_to_string(outside.join("x.txt")).expect("the file outside"),
        "SECRET-BEHIND-A-HARD-LINK\n"
    );
}

#[test]
fn the_rule_of_the_parameters_says_exactly_what_the_entry_point_takes() {
    let accepted = [
        ("u8", "7", "7"),
        ("u16", "7", "7"),
        ("u32", "7", "7"),
        ("u64", "18446744073709551615", "18446744073709551615"),
        ("i8", "-7", "-7"),
        ("i16", "-7", "-7"),
        ("i32", "-7", "-7"),
        ("i64", "-9223372036854775808", "-9223372036854775808"),
        ("isize", "-7", "-7"),
        ("usize", "7", "7"),
        ("bool", "true", "true"),
        ("&str", "abc", "\"abc\""),
        ("&'static str", "abc", "\"abc\""),
        ("Option<&str>", "abc", "Some(\"abc\")"),
    ];
    let refused = [
        "u128",
        "i128",
        "String",
        "Option<String>",
        "Option<u8>",
        "char",
        "f64",
        "&mut str",
    ];
    let mut files = vec![(String::from("index.rs"), String::from(Live::DOUBLED))];
    for (index, (kind, _, _)) in accepted.iter().enumerate() {
        files.push((
            format!("yes{index}.rs"),
            format!("pub fn run(v: {kind}) -> String {{\n    format!(\"{{v:?}}\")\n}}\n"),
        ));
    }
    for (index, kind) in refused.iter().enumerate() {
        files.push((
            format!("no{index}.rs"),
            format!("pub fn run(v: {kind}) -> String {{\n    format!(\"{{v:?}}\")\n}}\n"),
        ));
    }
    let laid: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    let live = Live::interface("entry-types", &laid);
    let token = format!("Bearer {}", Live::TOKEN);
    let index = live.send(
        format!(
            "GET /.rusterpret/api HTTP/1.1\r\nHost: {}\r\nAuthorization: {token}\r\n\r\n",
            live.address
        )
        .as_bytes(),
    );
    let operations = Parsed::parse(&index.body);
    let summary = Entry::described(operations.get("operations").items(), "run", "description");
    let row = include_str!("../README.md")
        .lines()
        .find(|line| line.starts_with("| Entry point |"))
        .expect("the row of the entry point in the README");
    for said in [
        "integer types up to 64 bits",
        "`bool`",
        "`&str`",
        "`Option<&str>`",
    ] {
        assert!(summary.contains(said), "{said}: {summary}");
        assert!(row.contains(said), "{said}: {row}");
    }
    for (index, (kind, value, shown)) in accepted.iter().enumerate() {
        let reply = live.get(&format!("/yes{index}?v={value}"));
        assert_eq!((reply.status, reply.body.as_str()), (200, *shown), "{kind}");
        let described = Parsed::parse(
            &live
                .api("describe", &format!("{{\"page\":\"/yes{index}\"}}"))
                .body,
        );
        assert_eq!(described.get("state").text(), "ready", "{kind}");
        assert_eq!(
            described.get("parameters").items()[0].get("type").text(),
            match *kind {
                "&'static str" => "&str",
                "Option<&str>" => "std::option::Option<&str>",
                other => other,
            },
            "{kind}"
        );
    }
    for (index, kind) in refused.iter().enumerate() {
        let reply = live.get(&format!("/no{index}?v=1"));
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{kind}: {}",
            reply.body
        );
        assert!(
            reply.body.contains(
                "the entry point must be `pub fn run` with parameters of integer types up to 64 bits"
            ),
            "{kind}: {}",
            reply.body
        );
    }
}

struct Long;

impl Long {
    const TYPE: &'static str = "pub fn run() -> i32 {\n    let x = (0..3).map(|a| a + 1).filter(|a| *a > 0).map(|a| a * 2).zip(0..3).map(|(a, b)| a + b).enumerate().skip(1).take(2).peekable();\n    let y: i32 = x;\n    y\n}\n";

    fn noted(note: usize, calls: usize, denied: bool) -> String {
        let mut page = String::new();
        if denied {
            page.push_str("#![deny(deprecated)]\n\n");
        }
        page.push_str(&format!(
            "#[deprecated(note = \"{}\")]\nfn old() -> i32 {{\n    1\n}}\n\npub fn run() -> i32 {{\n    let mut total = 0;\n",
            "n".repeat(note)
        ));
        for _ in 0..calls {
            page.push_str("    total += old();\n");
        }
        page.push_str("    total\n}\n");
        page
    }

    fn files(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .expect("the served folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn bounded(diagnostics: &Parsed, way: &str) -> usize {
        let items = diagnostics.get("items").items();
        assert_eq!(diagnostics.get("truncated"), &Parsed::Flag(true), "{way}");
        for item in items {
            let message = item.get("message").text();
            assert!(message.len() <= 4096 + 64, "{way}: {} bytes", message.len());
            assert!(
                message.ends_with("more bytes]"),
                "{way}: {}",
                &message[message.len() - 40..]
            );
        }
        let omitted: usize = Warned::said(diagnostics.find("omitted"))
            .parse()
            .unwrap_or_else(|_| panic!("{way}: no count of the left out entries"));
        items.len() + omitted
    }
}

#[test]
fn the_analysis_writes_no_file_for_a_long_type_with_and_without_the_interface() {
    for (name, interface) in [("long-type-interface", true), ("long-type-plain", false)] {
        let files = [("index.rs", Long::TYPE)];
        let live = if interface {
            Live::interface(name, &files)
        } else {
            Live::folder(name, &files)
        };
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{}",
            reply.body
        );
        assert!(reply.body.contains("error[E0308]"), "{}", reply.body);
        assert!(reply.body.contains("Peekable<"), "{}", reply.body);
        assert!(
            !reply.body.contains("has been written to"),
            "{}",
            reply.body
        );
        assert_eq!(Long::files(&live.site("")), ["index.rs"], "{name}");
    }
}

#[test]
fn diagnostics_of_any_size_stay_within_their_limits_through_every_way() {
    let page = Long::noted(100_000, 1_000, false);
    let files = [("index.rs", page.as_str())];
    let live = Live::interface("long-notes-api", &files);
    let reply = live.api("describe", r#"{"page":"/"}"#);
    assert_eq!(reply.status, 200);
    assert!(reply.body.len() < 1024 * 1024, "{} bytes", reply.body.len());
    let described = Parsed::parse(&reply.body);
    assert_eq!(
        Long::bounded(described.get("diagnostics"), "api describe"),
        1_000
    );
    let ran = live.api("run", r#"{"page":"/"}"#);
    assert!(ran.body.len() < 1024 * 1024, "{} bytes", ran.body.len());
    let ran = Parsed::parse(&ran.body);
    assert_eq!(ran.get("body").text(), "1000");
    assert_eq!(ran.get("diagnostics"), described.get("diagnostics"));
    let told = live.errors.shown();
    assert!(
        told.len() < 1024 * 1024,
        "{} bytes on standard error",
        told.len()
    );
    assert!(
        told.contains("more bytes of diagnostics, which were left out"),
        "the end of the text"
    );
    drop(live);

    let live = Live::interface("long-notes-http", &files);
    let reply = live.mcp(
        &[
            Wire::VERSION,
            ("Mcp-Method", "tools/call"),
            ("Mcp-Name", "describe"),
        ],
        &Wire::call(1, "describe", r#"{"page":"/"}"#, true),
    );
    assert!(reply.body.len() < 1024 * 1024, "{} bytes", reply.body.len());
    let described = Parsed::parse(&Wire::returned(&reply.body));
    assert_eq!(
        Long::bounded(described.get("diagnostics"), "mcp over http"),
        1_000
    );
    drop(live);

    let mut pipe = Pipe::open("long-notes-stdio", &files);
    let line = pipe.ask(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"describe","arguments":{"page":"/"}}}"#);
    assert!(line.len() < 1024 * 1024, "{} bytes", line.len());
    let described = Parsed::parse(&line)
        .get("result")
        .get("structuredContent")
        .clone();
    assert_eq!(
        Long::bounded(described.get("diagnostics"), "mcp over stdio"),
        1_000
    );

    let single = Long::noted(400_000, 1, true);
    let live = Live::interface("long-note-single", &[("index.rs", single.as_str())]);
    let reply = live.api("describe", r#"{"page":"/"}"#);
    assert!(reply.body.len() < 1024 * 1024, "{} bytes", reply.body.len());
    let described = Parsed::parse(&reply.body);
    assert_eq!(described.get("state").text(), "diagnostic");
    let report = described.get("report").text();
    assert!(report.len() < 300 * 1024, "{} bytes", report.len());
    assert!(
        report
            .trim_end()
            .ends_with("more bytes of diagnostics, which were left out."),
        "{}",
        &report[report.len() - 200..]
    );
    let items = described.get("diagnostics").get("items").items();
    assert_eq!(items.len(), 1);
    let message = items[0].get("message").text();
    assert!(
        message.starts_with("use of deprecated function `old`: nnn"),
        "{}",
        &message[..60]
    );
    assert!(
        message.ends_with("more bytes]"),
        "{}",
        &message[message.len() - 40..]
    );
}

#[test]
fn while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder() {
    let cache = Path::new(Live::CACHE)
        .canonicalize()
        .expect("the cache folder of the tests");
    let page = format!(
        "#[path = {:?}]\nmod elsewhere;\n\npub fn run() -> i32 {{\n    1\n}}\n",
        cache.join("elsewhere.rs").display().to_string()
    );
    let live = Live::interface("message-paths", &[("index.rs", page.as_str())]);
    let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
    assert_eq!(described.get("state").text(), "diagnostic", "{described:?}");
    assert!(
        described
            .get("report")
            .text()
            .contains(&cache.display().to_string()),
        "{described:?}"
    );
    let diagnostics = described.get("diagnostics");
    let mut strings = Vec::new();
    Warned::strings(diagnostics, &mut strings);
    assert!(
        strings
            .iter()
            .any(|text| text.contains("<cache>/elsewhere.rs")),
        "{diagnostics:?}"
    );
    for text in &strings {
        assert!(!text.contains(&cache.display().to_string()), "{text}");
        assert!(!text.contains(Live::CACHE), "{text}");
    }
}

struct Hard;

impl Hard {
    const LINK: &'static str = "use std::fs;\n\npub fn run() -> String {\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{:?}\", fs::hard_link(\"a/up\", \"a/h\"))\n}\n";
    const MOVER: &'static str = "use std::fs;\n\npub fn run() -> String {\n    let _ = fs::metadata(\"index.rs\");\n    let mut moved = 0u64;\n    while fs::metadata(\"stop\").is_err() {\n        if fs::rename(\"a/h\", \"a/r\").is_ok() {\n            moved += 1;\n        }\n    }\n    format!(\"moved {moved}\")\n}\n";

    fn staged(folder: &Path) -> Vec<String> {
        fs::read_dir(folder)
            .expect("a folder of the site")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".rusterpret-link-"))
            .collect()
    }
}

#[test]
fn a_hard_link_of_a_link_with_parent_is_never_made_while_a_page_moves_its_name() {
    let live = Live::interface(
        "hard-link-race",
        &[
            ("index.rs", Live::DOUBLED),
            ("link.rs", Hard::LINK),
            ("mover.rs", Hard::MOVER),
        ],
    );
    for folder in ["a", "c"] {
        fs::create_dir_all(live.site(folder)).expect("a folder of the site");
    }
    fs::write(live.site("c/x.txt"), "innen").expect("a file of the site");
    Live::put(&live.directory.join("c/x.txt"), b"SECRET-OF-THE-RACE\n");
    std::os::unix::fs::symlink("../c", live.site("a/up")).expect("a link of the developer");
    fs::write(live.site("stop"), "").expect("the stop file");
    assert_eq!(live.get("/mover").body, "moved 0");
    fs::remove_file(live.site("stop")).expect("the stop file");
    let stopped = std::sync::atomic::AtomicBool::new(false);
    let mut outcomes: Vec<(u16, String)> = Vec::new();
    thread::scope(|scope| {
        scope.spawn(|| {
            while !stopped.load(std::sync::atomic::Ordering::SeqCst) {
                let _ = live.get("/mover");
            }
        });
        for _ in 0..1_000 {
            let reply = live.get("/link");
            outcomes.push((
                reply.status,
                reply.body.lines().next().unwrap_or("").to_owned(),
            ));
        }
        fs::write(live.site("stop"), "").expect("the stop file");
        stopped.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    for (status, body) in &outcomes {
        assert_eq!(*status, 501, "{body}");
        assert!(body.contains("with `..` in its target"), "{body}");
    }
    for name in ["a/h", "a/r"] {
        assert!(
            fs::symlink_metadata(live.site(name)).is_err(),
            "{name} exists: {:?}",
            fs::read_link(live.site(name))
        );
    }
    for folder in ["", "a"] {
        assert_eq!(
            Hard::staged(&live.site(folder)),
            Vec::<String>::new(),
            "{folder}"
        );
    }
    assert_eq!(
        fs::read_to_string(live.directory.join("c/x.txt")).expect("the file outside"),
        "SECRET-OF-THE-RACE\n"
    );
}

#[test]
fn a_hard_link_onto_a_name_that_exists_is_refused_as_natively() {
    let live = Live::interface("hard-link-exists", &[("index.rs", Live::DOUBLED)]);
    fs::create_dir_all(live.site("a/sub")).expect("a folder of the site");
    fs::write(live.site("a/exists.txt"), "schon da").expect("a file of the site");
    fs::write(live.site("a/file.txt"), "datei").expect("a file of the site");
    std::os::unix::fs::symlink("sub", live.site("a/plain")).expect("a link of the developer");
    std::os::unix::fs::symlink("../c", live.site("a/up")).expect("a link of the developer");
    let cases = [
        ("a/plain", "a/exists.txt", "Err(Os { code: 17,"),
        ("a/file.txt", "a/exists.txt", "Err(Os { code: 17,"),
        ("a/plain", "a/plain", "Err(Os { code: 17,"),
        ("a/plain", "a/sub", "Err(Os { code: 17,"),
        ("a/up", "a/exists.txt", "Err(Os { code: 17,"),
        ("a/missing", "a/new", "Err(Os { code: 2,"),
        ("a/plain", "a/fresh", "Ok(())"),
    ];
    for (index, (from, to, expected)) in cases.iter().enumerate() {
        let text = format!(
            "use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", fs::hard_link({from:?}, {to:?}))\n}}\n"
        );
        let name = format!("x{index}");
        let written = live.api(
            "write",
            &format!(
                "{{\"file\":\"{name}.rs\",\"content\":{}}}",
                Wire::quoted(&text)
            ),
        );
        assert_eq!(written.status, 200, "{}", written.body);
        let reply = live.get(&format!("/{name}"));
        assert_eq!(reply.status, 200, "{from} {to}: {}", reply.body);
        assert!(
            reply.body.starts_with(expected),
            "{from} {to}: {}",
            reply.body
        );
    }
    assert_eq!(
        fs::read_link(live.site("a/fresh")).expect("the hard link of the link"),
        Path::new("sub")
    );
    assert_eq!(
        fs::read_to_string(live.site("a/exists.txt")).expect("the file that was there"),
        "schon da"
    );
    assert_eq!(Hard::staged(&live.site("a")), Vec::<String>::new());
}

impl Long {
    const KINDS: [(&'static str, &'static str); 4] = [
        ("quote", "\\\""),
        ("backslash", "\\\\"),
        ("control", "\\x01"),
        ("letter", "é"),
    ];
    const CALLS: usize = 300;

    fn written(fragment: &str) -> String {
        let mut page = format!(
            "#![deny(deprecated)]\n\n#[deprecated(note = \"{}\")]\nfn old() -> i32 {{\n    1\n}}\n\npub fn run() -> i32 {{\n    let mut total = 0;\n",
            fragment.repeat(30_000)
        );
        for _ in 0..Self::CALLS {
            page.push_str("    total += old();\n");
        }
        page.push_str("    total\n}\n");
        page
    }

    fn answered(answer: &str, way: &str) {
        assert!(answer.len() < 1024 * 1024, "{way}: {} bytes", answer.len());
    }

    fn counted(result: &Parsed, way: &str) {
        let diagnostics = result.get("diagnostics");
        assert_eq!(diagnostics.get("truncated"), &Parsed::Flag(true), "{way}");
        let omitted: usize = Warned::said(diagnostics.find("omitted"))
            .parse()
            .expect("omitted");
        assert_eq!(
            diagnostics.get("items").items().len() + omitted,
            Self::CALLS,
            "{way}"
        );
    }
}

#[test]
fn diagnostics_stay_below_one_mebibyte_of_json_through_every_way_for_any_character() {
    let pages: Vec<(String, String)> = Long::KINDS
        .iter()
        .map(|(name, fragment)| (format!("{name}.rs"), Long::written(fragment)))
        .collect();
    let mut files: Vec<(&str, &str)> = vec![("index.rs", Live::DOUBLED)];
    files.extend(
        pages
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    );

    let live = Live::interface("json-size-api", &files);
    for (name, _) in Long::KINDS {
        for (operation, arguments) in [
            ("describe", format!("{{\"page\":\"/{name}\"}}")),
            ("run", format!("{{\"page\":\"/{name}\"}}")),
        ] {
            let way = format!("api {operation} {name}");
            let reply = live.api(operation, &arguments);
            assert_eq!(reply.status, 200, "{way}");
            Long::answered(&reply.body, &way);
            let result = Parsed::parse(&reply.body);
            Long::counted(&result, &way);
            let text = match operation {
                "describe" => result.get("report").text(),
                _ => result.get("body").text(),
            };
            assert!(
                text.contains("more bytes of diagnostics, which were left out"),
                "{way}"
            );
        }
    }
    drop(live);

    let live = Live::interface("json-size-http", &files);
    let mut id = 0;
    for (name, _) in Long::KINDS {
        for operation in ["describe", "run"] {
            id += 1;
            let way = format!("mcp over http {operation} {name}");
            let reply = live.mcp(
                &[
                    Wire::VERSION,
                    ("Mcp-Method", "tools/call"),
                    ("Mcp-Name", operation),
                ],
                &Wire::call(id, operation, &format!("{{\"page\":\"/{name}\"}}"), true),
            );
            assert_eq!(reply.status, 200, "{way}");
            Long::answered(&reply.body, &way);
            Long::counted(&Parsed::parse(&Wire::returned(&reply.body)), &way);
        }
    }
    drop(live);

    let mut pipe = Pipe::open("json-size-stdio", &files);
    for (name, _) in Long::KINDS {
        for operation in ["describe", "run"] {
            let way = format!("mcp over stdio {operation} {name}");
            let line = pipe.ask(&format!(
                r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"{operation}","arguments":{{"page":"/{name}"}}}}}}"#
            ));
            Long::answered(&line, &way);
            let result = Parsed::parse(&line)
                .get("result")
                .get("structuredContent")
                .clone();
            Long::counted(&result, &way);
        }
    }
}

#[test]
fn a_hard_link_that_follows_a_link_links_the_file_like_native_rust() {
    let page = "use std::fs;\nuse std::os::unix::fs::MetadataExt;\n\n#[cfg(target_vendor = \"apple\")]\nconst HERE: i32 = -2;\n#[cfg(target_vendor = \"apple\")]\nconst FOLLOW: i32 = 0x40;\n#[cfg(not(target_vendor = \"apple\"))]\nconst HERE: i32 = -100;\n#[cfg(not(target_vendor = \"apple\"))]\nconst FOLLOW: i32 = 0x400;\n\nunsafe extern \"C\" {\n    fn linkat(from_folder: i32, from: *const u8, to_folder: i32, to: *const u8, flags: i32) -> i32;\n}\n\npub fn run() -> String {\n    let _ = fs::remove_file(\"f/hard\");\n    let _ = fs::remove_file(\"f/link\");\n    fs::create_dir_all(\"f\").unwrap();\n    fs::write(\"f/data.txt\", \"daten\").unwrap();\n    std::os::unix::fs::symlink(\"data.txt\", \"f/link\").unwrap();\n    let made = unsafe { linkat(HERE, c\"f/link\".as_ptr().cast(), HERE, c\"f/hard\".as_ptr().cast(), FOLLOW) };\n    let kind = fs::symlink_metadata(\"f/hard\").map(|data| data.file_type().is_symlink());\n    let count = fs::metadata(\"f/data.txt\").map(|data| data.nlink());\n    format!(\"{made} {kind:?} {count:?} {:?}\", fs::read_to_string(\"f/hard\"))\n}\n";
    let live = Live::folder(
        "hard-link-follow",
        &[("index.rs", Live::DOUBLED), ("follow.rs", page)],
    );
    let work = live.directory.join("native");
    let main = "\nfn main() {\n    print!(\"{}\", run());\n}\n";
    let binary = Process::built("follow.rs", page, main, &work);
    let folder = work.join("folder");
    fs::create_dir_all(&folder).expect("the folder of the native program");
    for round in 0..2 {
        let native = Command::new(&binary)
            .current_dir(&folder)
            .output()
            .expect("the native program must run");
        let native = String::from_utf8_lossy(&native.stdout).into_owned();
        assert_eq!(native, "0 Ok(false) Ok(2) Ok(\"daten\")", "round {round}");
        let reply = live.get("/follow");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "round {round}"
        );
    }
    assert_eq!(Hard::staged(&live.site("f")), Vec::<String>::new());
}

impl Hard {
    const TOGGLE: &'static str = "use std::fs;\nuse std::os::unix::fs::PermissionsExt;\n\npub fn run() -> String {\n    let _ = fs::metadata(\"index.rs\");\n    let mut turns = 0u64;\n    while fs::metadata(\"stop\").is_err() {\n        let _ = fs::set_permissions(\"a\", fs::Permissions::from_mode(0o555));\n        let _ = fs::set_permissions(\"a\", fs::Permissions::from_mode(0o755));\n        turns += 1;\n    }\n    format!(\"turns {turns}\")\n}\n";
    const FILE: &'static str = "use std::fs;\n\npub fn run(n: &str) -> String {\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{:?}\", fs::hard_link(\"a/file.txt\", format!(\"a/h{n}\")))\n}\n";
}

#[test]
fn a_hard_link_leaves_no_name_with_parent_and_names_every_rest_in_the_log() {
    let live = Live::interface(
        "hard-link-rest",
        &[
            ("index.rs", Live::DOUBLED),
            ("link.rs", Hard::LINK),
            ("toggle.rs", Hard::TOGGLE),
            ("file.rs", Hard::FILE),
        ],
    );
    for folder in ["a", "c"] {
        fs::create_dir_all(live.site(folder)).expect("a folder of the site");
    }
    fs::write(live.site("a/file.txt"), "datei").expect("a file of the site");
    Live::put(&live.directory.join("c/x.txt"), b"SECRET-OF-THE-REST\n");
    std::os::unix::fs::symlink("../c", live.site("a/up")).expect("a link of the developer");
    let stopped = std::sync::atomic::AtomicBool::new(false);
    let mut climbing = Vec::new();
    thread::scope(|scope| {
        scope.spawn(|| {
            while !stopped.load(std::sync::atomic::Ordering::SeqCst) {
                let _ = live.get("/toggle");
            }
        });
        for index in 0..300 {
            let reply = live.get("/link");
            climbing.push((
                reply.status,
                reply.body.lines().next().unwrap_or("").to_owned(),
            ));
            let _ = live.get(&format!("/file?n={index}"));
        }
        fs::write(live.site("stop"), "").expect("the stop file");
        stopped.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(live.site("a"), fs::Permissions::from_mode(0o755)).expect("the mode");
    for (status, body) in &climbing {
        assert_eq!(*status, 501, "{body}");
        assert!(body.contains("with `..` in its target"), "{body}");
    }
    assert!(fs::symlink_metadata(live.site("a/h")).is_err());
    let logged = format!("{}\n{}", live.told(), live.errors.shown());
    for name in Hard::staged(&live.site("a")) {
        let target = fs::read_link(live.site(&format!("a/{name}")));
        assert!(
            target.is_err(),
            "{name} is a link to {target:?}, made of a link with `..`"
        );
        assert!(
            logged.contains(&format!("a/{name} was left behind by a hard link")),
            "{name} is not in the log"
        );
    }
    assert_eq!(Hard::staged(&live.site("")), Vec::<String>::new());
    assert_eq!(
        fs::read_to_string(live.directory.join("c/x.txt")).expect("the file outside"),
        "SECRET-OF-THE-REST\n"
    );
}

struct Local;

impl Local {
    const ORIGIN: &'static str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/research/2026-12-05-local-library/project"
    );
    const FILES: [&'static str; 7] = [
        "Cargo.toml",
        "Cargo.lock",
        "index.rs",
        "rust-toolchain.toml",
        "src/main.rs",
        "mylib/Cargo.toml",
        "mylib/src/lib.rs",
    ];
    const LIBRARY: &'static str = "mylib/src/lib.rs";
    const BODY: &'static str = "self.start + 1";
    const PAGE: &'static str = r#"{"page":"/"}"#;

    fn origin(file: &str) -> String {
        fs::read_to_string(Path::new(Self::ORIGIN).join(file)).expect("a file of the local project")
    }

    fn project(name: &str) -> Project {
        let files = Self::FILES.map(|file| (file, Self::origin(file)));
        let laid: Vec<(&str, &str)> = files
            .iter()
            .map(|(file, content)| (*file, content.as_str()))
            .collect();
        Project::lay(name, &laid)
    }

    fn library(step: u32) -> String {
        Self::origin(Self::LIBRARY).replace(Self::BODY, &format!("self.start + {step}"))
    }

    fn change(project: &Project, step: u32) {
        fs::write(project.site.join(Self::LIBRARY), Self::library(step))
            .expect("the change of the library");
    }

    fn written(step: u32) -> String {
        format!(
            "{{\"file\":\"{}\",\"content\":{}}}",
            Self::LIBRARY,
            Wire::quoted(&Self::library(step))
        )
    }

    fn natives(name: &str) -> [(u16, String); 2] {
        let project = Self::project(name);
        let before = project.native();
        Self::change(&project, 2);
        let after = project.native();
        [(200, before), (200, after)]
    }

    fn described(described: &Parsed, way: &str) {
        let dependencies = described.get("dependencies");
        assert_eq!(dependencies.get("state").text(), "ready", "{way}");
        let libraries = dependencies.get("libraries").items();
        assert_eq!(libraries.len(), 1, "{way}");
        assert_eq!(libraries[0].get("name").text(), "mylib", "{way}");
        assert_eq!(libraries[0].get("path").text(), "mylib", "{way}");
    }
}

#[test]
fn a_change_of_one_function_of_a_local_library_alone_gives_the_new_result_at_the_next_request() {
    let project = Local::project("local-library");
    let page = fs::read(project.site.join("index.rs")).expect("the page");
    let one = project.native();
    let live = project.serve(&[], &[]);
    let before = live.get("/");
    assert_eq!(
        (before.status, before.body.as_str()),
        (200, one.as_str()),
        "{}",
        live.told()
    );
    for step in [2, 3, 2] {
        Local::change(&project, step);
        let native = project.native();
        let after = live.get("/");
        assert_eq!(
            (after.status, after.body.as_str()),
            (200, native.as_str()),
            "the body changed to `self.start + {step}`, under the same name and signature\n{}",
            live.told()
        );
    }
    assert_eq!(
        fs::read(project.site.join("index.rs")).expect("the page"),
        page,
        "the page stays untouched"
    );
    let told = live.told();
    assert_eq!(
        told.matches("prepared the dependencies of").count(),
        1,
        "a change of the library runs no cargo\n{told}"
    );
}

#[test]
fn a_changed_file_of_a_local_library_with_an_older_time_gives_the_new_result() {
    let project = Local::project("local-older");
    let live = project.serve(&[], &[]);
    let before = live.get("/");
    assert_eq!(
        (before.status, before.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    Local::change(&project, 2);
    fs::File::options()
        .write(true)
        .open(project.site.join(Local::LIBRARY))
        .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(946_684_800)))
        .expect("a time older than the first preparation");
    let after = live.get("/");
    assert_eq!(
        (after.status, after.body.as_str()),
        (200, "2"),
        "the content changed and its time went back\n{}",
        live.told()
    );
}

#[test]
fn a_change_of_one_function_of_a_local_library_runs_through_the_interface_over_the_api_and_both_ways_of_mcp()
 {
    let expected = Local::natives("local-native");
    let edited = Local::written(2);

    let project = Local::project("local-api");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let operated = |operation: &str, arguments: &str| {
        let reply = live.api(operation, arguments);
        assert_eq!(reply.status, 200, "{operation}: {}", reply.body);
        Parsed::parse(&reply.body)
    };
    let before = Section::answer(&operated("run", Local::PAGE));
    Local::described(&operated("describe", Local::PAGE), "api");
    operated("write", &edited);
    let after = Section::answer(&operated("run", Local::PAGE));
    assert_eq!([before, after], expected, "api\n{}", live.told());
    drop(live);

    let project = Local::project("local-mcp-http");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let called = |tool: &'static str, arguments: &str| {
        let reply = live.mcp(
            &[
                Wire::VERSION,
                ("Mcp-Method", "tools/call"),
                ("Mcp-Name", tool),
            ],
            &Wire::call(1, tool, arguments, true),
        );
        assert_eq!(reply.status, 200, "{tool}: {}", reply.body);
        Parsed::parse(&Wire::returned(&reply.body))
    };
    let before = Section::answer(&called("run", Local::PAGE));
    Local::described(&called("describe", Local::PAGE), "mcp over http");
    called("write", &edited);
    let after = Section::answer(&called("run", Local::PAGE));
    assert_eq!([before, after], expected, "mcp over http\n{}", live.told());
    drop(live);

    let project = Local::project("local-mcp-stdio");
    let mut command = Live::server();
    command
        .arg("mcp")
        .arg(&project.site)
        .env("CARGO_HOME", &project.home);
    let mut pipe = Pipe::piped(command, project.site.clone());
    let before = Section::answer(&Effects::answered(&mut pipe, "run", Local::PAGE));
    Local::described(
        &Effects::answered(&mut pipe, "describe", Local::PAGE),
        "mcp over stdio",
    );
    Effects::answered(&mut pipe, "write", &edited);
    let after = Section::answer(&Effects::answered(&mut pipe, "run", Local::PAGE));
    assert_eq!([before, after], expected, "mcp over stdio");
}

struct Shared;

impl Shared {
    const TOP: &'static str = "[package]\nname = \"shared-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nhelper = { path = \"helper\", features = [\"loud\"] }\nnewer = { path = \"newer\" }\n";
    const PAGE: &'static str = "pub fn run(kind: u32, x: i32) -> i32 {\n    match kind {\n        0 => helper::mode(),\n        1 => helper::order(),\n        2 => newer::order(),\n        3 => helper::distance(),\n        4 => helper::grow(x),\n        5 => helper::refuse(x),\n        _ => newer::twice(x),\n    }\n}\n";
    const MAIN: &'static str = "fn main() {\n    let given: Vec<i64> = std::env::args().skip(1).take(2).map(|text| text.parse().unwrap()).collect();\n    println!(\"{}\", shared_page::run(given[0] as u32, given[1] as i32));\n}\n";
    const HELPER: &'static str = "[package]\nname = \"helper\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[features]\nloud = []\nquiet = []\n\n[dependencies]\nstrsim = \"=0.11.1\"\n";
    const NEWER: &'static str =
        "[package]\nname = \"newer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    const ORDER: &'static str = "use std::cell::RefCell;\n\npub struct Noted<'a>(&'a RefCell<Vec<i32>>, i32);\n\nimpl Drop for Noted<'_> {\n    fn drop(&mut self) {\n        self.0.borrow_mut().push(self.1);\n    }\n}\n\nimpl Noted<'_> {\n    fn none(&self) -> Option<i32> {\n        None\n    }\n}\n\npub fn order() -> i32 {\n    let log = RefCell::new(Vec::new());\n    if let Some(_) = Noted(&log, 1).none() {\n        log.borrow_mut().push(9);\n    } else {\n        log.borrow_mut().push(2);\n    }\n    log.borrow_mut().push(3);\n    let seen = log.borrow().clone();\n    seen.iter().fold(0, |sum, step| sum * 10 + step)\n}\n";
    const HELPING: &'static str = "\npub fn mode() -> i32 {\n    if cfg!(feature = \"loud\") {\n        1\n    } else if cfg!(feature = \"quiet\") {\n        2\n    } else {\n        0\n    }\n}\n\npub fn distance() -> i32 {\n    strsim::hamming(\"caf\u{e9}\", \"Kanu\").map_or(-1, |found| found as i32)\n}\n\npub fn grow(x: i32) -> i32 {\n    x * 2\n}\n\npub fn refuse(x: i32) -> i32 {\n    if x > 5 {\n        panic!(\"{x} is too large for the helper\");\n    }\n    x\n}\n";
    const TWICE: &'static str = "\npub fn twice(x: i32) -> i32 {\n    x + x\n}\n";
    const INPUTS: [(u32, i32); 10] = [
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 3),
        (4, i32::MAX),
        (5, 3),
        (5, 9),
        (6, 4),
        (6, -21),
    ];

    fn project(name: &str) -> Project {
        let helper = format!("{}{}", Self::ORDER, Self::HELPING);
        let newer = format!("{}{}", Self::ORDER, Self::TWICE);
        let project = Project::lay(
            name,
            &[
                ("Cargo.toml", Self::TOP),
                ("index.rs", Self::PAGE),
                ("src/main.rs", Self::MAIN),
                ("rust-toolchain.toml", &Local::origin("rust-toolchain.toml")),
                ("helper/Cargo.toml", Self::HELPER),
                ("helper/src/lib.rs", &helper),
                ("newer/Cargo.toml", Self::NEWER),
                ("newer/src/lib.rs", &newer),
            ],
        );
        project.locked();
        project
    }

    fn panicked(text: &str) -> Option<String> {
        let at = text.find("panicked at ")?;
        let rest = &text[at..];
        let mut lines = rest.lines();
        Some(format!("{}\n{}", lines.next()?, lines.next()?))
    }

    fn native(project: &Project, kind: u32, x: i32) -> (bool, String) {
        let target = project.directory.join("native").display().to_string();
        let output = project.cargo(&[
            "run",
            "--locked",
            "--offline",
            "-q",
            "--target-dir",
            &target,
            "--",
            &kind.to_string(),
            &x.to_string(),
        ]);
        match output.status.success() {
            true => (
                true,
                String::from_utf8_lossy(&output.stdout).trim().to_owned(),
            ),
            false => {
                let error = String::from_utf8_lossy(&output.stderr);
                (
                    false,
                    Self::panicked(&error).unwrap_or_else(|| error.into_owned()),
                )
            }
        }
    }

    fn compared(project: &Project, live: &Live, case: &str) {
        for (kind, x) in Self::INPUTS {
            let (ran, native) = Self::native(project, kind, x);
            let reply = live.get(&format!("/?kind={kind}&x={x}"));
            match ran {
                true => assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, native.as_str()),
                    "{case}: run({kind}, {x})\n{}",
                    live.told()
                ),
                false => {
                    assert_eq!(
                        reply.status, 500,
                        "{case}: run({kind}, {x})\n{}\nnatively:\n{native}",
                        reply.body
                    );
                    assert_eq!(
                        Self::panicked(&reply.body),
                        Some(native.clone()),
                        "{case}: run({kind}, {x})\n{}",
                        reply.body
                    );
                }
            }
        }
    }

    fn words(line: &str) -> Vec<String> {
        let (mut words, mut word, mut quoted, mut started) =
            (Vec::new(), String::new(), false, false);
        for sign in line.chars() {
            match sign {
                '\'' => {
                    quoted = !quoted;
                    started = true;
                }
                ' ' if !quoted => {
                    if started {
                        words.push(std::mem::take(&mut word));
                    }
                    started = false;
                }
                other => {
                    word.push(other);
                    started = true;
                }
            }
        }
        if started {
            words.push(word);
        }
        words
    }

    fn bound(project: &Project, live: &Live, round: &str, count: usize, page: &str) {
        let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
        let libraries = described.get("dependencies").get("libraries").items();
        assert_eq!(
            libraries.len(),
            count,
            "{round}: {:?}",
            described.get("dependencies")
        );
        let arguments = |library: &Parsed| -> Vec<String> {
            let mut given: Vec<String> = library
                .get("arguments")
                .items()
                .iter()
                .map(|argument| argument.text().to_owned())
                .collect();
            for used in library.get("uses").items() {
                given.extend([String::from("--extern"), format!("{}=", used.text())]);
            }
            given
        };
        let first = arguments(&libraries[0]);
        let target = first
            .iter()
            .position(|argument| argument == "--target")
            .and_then(|at| first.get(at + 1))
            .cloned()
            .expect("a target among the arguments");
        let control = project.directory.join(round).display().to_string();
        let output = project.cargo(&[
            "check",
            "-v",
            "--locked",
            "--offline",
            "--target",
            &target,
            "--target-dir",
            &control,
        ]);
        let told = String::from_utf8_lossy(&output.stderr);
        let called = |name: &str| -> Vec<String> {
            let line = told
                .lines()
                .find(|line| {
                    line.contains("Running `") && line.contains(&format!("--crate-name {name} "))
                })
                .unwrap_or_else(|| panic!("{round}: cargo check -v compiled {name}\n{told}"));
            let command = line
                .split_once('`')
                .map(|(_, rest)| rest.trim_end_matches('`'))
                .unwrap_or_default();
            Self::words(command).into_iter().skip(1).collect()
        };
        let mut locals = Vec::new();
        for library in libraries {
            let name = library.get("name").text();
            locals.push(name.to_owned());
            let ours = arguments(library);
            let cargo = called(name);
            assert_eq!(
                Self::compared_arguments(&ours),
                Self::compared_arguments(&cargo),
                "{round}: the arguments of {name}: Rusterpret's and cargo's\n{ours:?}\n{cargo:?}"
            );
        }
        let ours: Vec<String> = described
            .get("dependencies")
            .get("page")
            .items()
            .iter()
            .map(|argument| argument.text().to_owned())
            .collect();
        let cargo = called(page);
        assert_eq!(
            Self::compared_page(&ours, &locals),
            Self::compared_page(&cargo, &locals),
            "{round}: the settings of the page: Rusterpret's and cargo's\n{ours:?}\n{cargo:?}"
        );
    }

    fn compared_page(words: &[String], locals: &[String]) -> Vec<String> {
        const PAIRED: [&str; 8] = [
            "--crate-name",
            "--crate-type",
            "--target",
            "-L",
            "--out-dir",
            "--sysroot",
            "--cap-lints",
            "-C",
        ];
        let stated = |name: &str| {
            words
                .windows(2)
                .filter(|pair| pair[0] == "-C")
                .find_map(|pair| pair[1].strip_prefix(name).map(str::to_owned))
        };
        let unoptimized = stated("opt-level=").is_none_or(|level| level == "0");
        let asserting = stated("debug-assertions=").map_or(unoptimized, |state| state == "on");
        let checking = stated("overflow-checks=").map_or(asserting, |state| state == "on");
        let mut kept = vec![
            format!("debug assertions {asserting}"),
            format!("overflow checks {checking}"),
            format!(
                "panic {}",
                stated("panic=").unwrap_or_else(|| String::from("unwind"))
            ),
        ];
        let mut index = 0;
        while index < words.len() {
            let word = words[index].as_str();
            index += 1;
            let value = words.get(index).cloned().unwrap_or_default();
            match word {
                "--cfg" | "--check-cfg" => {
                    kept.push(format!("{word} {value}"));
                    index += 1;
                }
                "--extern" => {
                    let name = value.split('=').next().unwrap_or_default().to_owned();
                    if !locals.contains(&name) {
                        kept.push(format!("--extern {name}"));
                    }
                    index += 1;
                }
                word if PAIRED.contains(&word) => index += 1,
                _ => {}
            }
        }
        kept.sort();
        kept
    }

    fn compared_arguments(words: &[String]) -> Vec<String> {
        const PAIRED: [&str; 11] = [
            "--crate-name",
            "--crate-type",
            "-C",
            "--check-cfg",
            "--cfg",
            "--target",
            "--extern",
            "-L",
            "--out-dir",
            "--sysroot",
            "--cap-lints",
        ];
        const LEFT_OUT: [&str; 7] = [
            "metadata=",
            "extra-filename=",
            "incremental=",
            "linker=",
            "strip=",
            "debuginfo=",
            "split-debuginfo=",
        ];
        const REPORTING: [&str; 3] = [
            "--error-format",
            "--json",
            "--force-warn=unused_crate_dependencies",
        ];
        let mut kept = Vec::new();
        let mut index = 0;
        while index < words.len() {
            let word = words[index].as_str();
            index += 1;
            if REPORTING
                .iter()
                .any(|reporting| word.starts_with(reporting))
            {
                continue;
            }
            if matches!(word, "-Zalways-encode-mir" | "-Zallow-features=") {
                continue;
            }
            if !word.starts_with('-') {
                continue;
            }
            if PAIRED.contains(&word) {
                let value = words.get(index).cloned().unwrap_or_default();
                index += 1;
                match word {
                    "-L" | "--out-dir" | "--sysroot" => continue,
                    "-C" if LEFT_OUT.iter().any(|left| value.starts_with(left)) => continue,
                    "--extern" => {
                        let name = value.split('=').next().unwrap_or_default().to_owned();
                        kept.push(format!("--extern {name}"));
                    }
                    _ => kept.push(format!("{word} {value}")),
                }
                continue;
            }
            kept.push(word.to_owned());
        }
        kept.sort();
        kept
    }
}

#[test]
fn local_libraries_run_like_native_rust_with_their_features_their_editions_a_crate_from_crates_io_an_overflow_and_a_panic()
 {
    let project = Shared::project("local-shared");
    assert_eq!(
        [(0, 0), (1, 0), (2, 0)].map(|(kind, x)| Shared::native(&project, kind, x).1),
        ["1", "213", "123"],
        "natively the feature is on, and the two editions drop the temporary of `if let` at different times"
    );
    let live = project.serve(&[], &[]);
    Shared::compared(&project, &live, "the feature loud on");
    project.manifest(&Shared::TOP.replace(", features = [\"loud\"]", ""));
    assert_eq!(
        Shared::native(&project, 0, 0).1,
        "0",
        "natively the feature is off"
    );
    Shared::compared(&project, &live, "the feature loud off");
    project.manifest(&format!(
        "{}\n[profile.dev]\nopt-level = 2\noverflow-checks = false\n",
        Shared::TOP
    ));
    assert_eq!(
        Shared::native(&project, 4, i32::MAX),
        (true, String::from("-2")),
        "natively the profile turns the overflow checks of the libraries off"
    );
    Shared::compared(
        &project,
        &live,
        "an optimized profile without overflow checks",
    );
}

#[test]
fn the_arguments_of_a_local_library_are_those_cargo_check_gives_the_same_unit() {
    let project = Shared::project("local-arguments");
    let live = project.serve(&["--api"], &Project::TOKEN);
    Shared::bound(&project, &live, "loud-on", 2, "shared_page");
    project.manifest(&Shared::TOP.replace(", features = [\"loud\"]", ""));
    Shared::bound(&project, &live, "loud-off", 2, "shared_page");
    project.manifest(&format!(
        "{}\n[profile.dev]\noverflow-checks = false\ndebug-assertions = false\ndebug = 0\n",
        Shared::TOP
    ));
    Shared::bound(&project, &live, "profile", 2, "shared_page");
    project.manifest(&format!(
        "{}\n[profile.dev]\nopt-level = 2\ndebug-assertions = false\n",
        Shared::TOP
    ));
    Shared::bound(&project, &live, "optimized", 2, "shared_page");
    drop(live);
    let project = Chain::project("local-chain-arguments");
    let live = project.serve(&["--api"], &Project::TOKEN);
    Shared::bound(&project, &live, "chain", 2, "chain_page");
}

#[test]
fn a_local_library_that_another_local_library_uses_runs_like_native_rust_and_a_change_of_it_alone_gives_the_new_result()
 {
    let project = Chain::project("local-chain");
    let (page, outer) = (
        fs::read(project.site.join("index.rs")).expect("the page"),
        fs::read(project.site.join(Chain::OUTER)).expect("the outer library"),
    );
    let live = project.serve(&[], &[]);
    for (factor, expected) in [(10, "42"), (100, "402"), (7, "30")] {
        Chain::change(&project, factor);
        let native = project.native();
        assert_eq!(native, expected, "natively with the factor {factor}");
        let reply = live.get("/?x=4");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "the factor {factor} in the inner library alone\n{}",
            live.told()
        );
    }
    assert_eq!(
        fs::read(project.site.join("index.rs")).expect("the page"),
        page
    );
    assert_eq!(
        fs::read(project.site.join(Chain::OUTER)).expect("the outer library"),
        outer
    );
    let told = live.told();
    assert_eq!(
        told.matches("prepared the dependencies of").count(),
        1,
        "a change of a local library runs no cargo\n{told}"
    );
    fs::write(project.site.join("index.rs"), Chain::UNDECLARED).expect("the page that names inner");
    let target = project.directory.join("native").display().to_string();
    let native = project.cargo(&[
        "build",
        "--locked",
        "--offline",
        "-q",
        "--target-dir",
        &target,
    ]);
    let error = String::from_utf8_lossy(&native.stderr);
    assert!(
        !native.status.success() && error.contains("error[E0433]"),
        "natively the page does not reach a library it does not name\n{error}"
    );
    let reply = live.get("/?x=4");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("error[E0433]"), "{}", reply.body);
}

#[test]
fn while_the_interface_is_on_a_local_library_below_a_name_with_a_dot_or_through_a_link_out_is_refused()
 {
    for (name, folder, said) in [
        (
            "local-dotted",
            ".hidden",
            "a local library lies below a name that starts with a dot",
        ),
        (
            "local-linked",
            "linked",
            "a path dependency leads outside the served folder",
        ),
    ] {
        let manifest = format!(
            "[package]\nname = \"guarded-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nsecretlib = {{ path = \"{folder}\" }}\n"
        );
        let library = [
            (
                "Cargo.toml",
                "[package]\nname = \"secretlib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("src/lib.rs", "pub fn value() -> i32 {\n    42\n}\n"),
        ];
        let project = Project::lay(
            name,
            &[
                ("Cargo.toml", manifest.as_str()),
                (
                    "index.rs",
                    "pub fn run() -> i32 {\n    secretlib::value()\n}\n",
                ),
            ],
        );
        match folder {
            "linked" => {
                let outside = project.directory.join("outside");
                for (file, content) in library {
                    Live::put(&outside.join(file), content.as_bytes());
                }
                std::os::unix::fs::symlink(&outside, project.site.join("linked"))
                    .expect("a link to a folder outside");
            }
            _ => {
                for (file, content) in library {
                    Live::put(&project.site.join(folder).join(file), content.as_bytes());
                }
            }
        }
        project.locked();
        let live = project.serve(&["--api"], &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name}: {}",
            reply.body
        );
        assert!(reply.body.contains(said), "{name}: {}", reply.body);
        for kept in ["secretlib", "42"] {
            assert!(!reply.body.contains(kept), "{name}: {kept}\n{}", reply.body);
        }
    }
}

#[test]
fn a_workspace_with_members_or_without_a_package_at_its_root_is_refused_as_not_supported_yet() {
    let library = [
        (
            "mylib/Cargo.toml",
            "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        ),
        ("mylib/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ("index.rs", "pub fn run() -> i32 {\n    mylib::value()\n}\n"),
    ];
    for (name, manifest, said) in [
        (
            "local-workspace",
            "[package]\nname = \"workspace-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[workspace]\nmembers = [\"mylib\"]\n\n[dependencies]\nmylib = { path = \"mylib\" }\n",
            "a workspace with members is not supported yet",
        ),
        (
            "local-virtual",
            "[workspace]\nmembers = [\"mylib\"]\nresolver = \"3\"\n",
            "a workspace without a package at its root is not supported yet",
        ),
    ] {
        let mut files = library.to_vec();
        files.push(("Cargo.toml", manifest));
        for (options, suffix) in [(&[][..], "plain"), (&["--api"][..], "interface")] {
            let project = Project::lay(&format!("{name}-{suffix}"), &files);
            project.locked();
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (501, "unsupported"),
                "{name} {options:?}: {}",
                reply.body
            );
            assert!(
                reply.body.contains(said),
                "{name} {options:?}: {}",
                reply.body
            );
        }
    }
}

#[test]
fn a_local_library_that_is_a_procedural_macro_or_asks_for_cargo_features_is_refused() {
    let page = "[package]\nname = \"guarded-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nlocal = { path = \"local\" }\n";
    let project = Project::lay(
        "local-macro",
        &[
            ("Cargo.toml", page),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    local::noted!()\n}\n",
            ),
            (
                "local/Cargo.toml",
                "[package]\nname = \"local\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\nproc-macro = true\n",
            ),
            (
                "local/src/lib.rs",
                "use proc_macro::TokenStream;\n\n#[proc_macro]\npub fn noted(_: TokenStream) -> TokenStream {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the macro inside ran\");\n    }\n    \"1\".parse().expect(\"a literal\")\n}\n",
            ),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    project.refused(
        &live,
        "local 0.1.0 is a procedural macro, which the compiler would run natively",
    );
    project.control();
    drop(live);

    let project = Project::lay(
        "local-features",
        &[
            ("Cargo.toml", page),
            ("index.rs", "pub fn run() -> i32 {\n    local::value()\n}\n"),
            (
                "local/Cargo.toml",
                "[package]\nname = \"local\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("local/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
    );
    project.locked();
    let backend = project.backend();
    Live::put(
        &project.site.join("local/Cargo.toml"),
        format!(
            "cargo-features = [\"codegen-backend\"]\n\n[package]\nname = \"local\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[profile.dev]\ncodegen-backend = {backend}\n"
        )
        .as_bytes(),
    );
    let live = project.serve(&["--api"], &Project::TOKEN);
    project.diagnosed(
        &live,
        "cargo-features in the manifest of a local library",
        "the feature `codegen-backend` is not in the list of allowed features: []",
    );
}

struct Chain;

impl Chain {
    const TOP: &'static str = "[package]\nname = \"chain-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nouter = { path = \"outer\" }\n";
    const PAGE: &'static str = "pub fn run(x: i32) -> i32 {\n    outer::value(x)\n}\n";
    const UNDECLARED: &'static str = "pub fn run(x: i32) -> i32 {\n    inner::scaled(x)\n}\n";
    const MAIN: &'static str = "fn main() {\n    println!(\"{}\", chain_page::run(4));\n}\n";
    const OUTER_MANIFEST: &'static str = "[package]\nname = \"outer\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ninner = { path = \"../inner\", features = [\"wide\"] }\n";
    const OUTER: &'static str = "outer/src/lib.rs";
    const OUTER_SOURCE: &'static str =
        "pub fn value(x: i32) -> i32 {\n    inner::scaled(x) + 1\n}\n";
    const INNER_MANIFEST: &'static str = "[package]\nname = \"inner\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\nwide = []\n\n[dependencies]\nstrsim = \"=0.11.1\"\n";
    const INNER: &'static str = "inner/src/lib.rs";

    fn inner(factor: i32) -> String {
        format!(
            "pub fn scaled(x: i32) -> i32 {{\n    let factor = if cfg!(feature = \"wide\") {{ {factor} }} else {{ 1 }};\n    x * factor + strsim::hamming(\"ab\", \"ax\").map_or(-1, |found| found as i32)\n}}\n"
        )
    }

    fn project(name: &str) -> Project {
        let inner = Self::inner(10);
        let project = Project::lay(
            name,
            &[
                ("Cargo.toml", Self::TOP),
                ("index.rs", Self::PAGE),
                ("src/main.rs", Self::MAIN),
                ("rust-toolchain.toml", &Local::origin("rust-toolchain.toml")),
                ("outer/Cargo.toml", Self::OUTER_MANIFEST),
                (Self::OUTER, Self::OUTER_SOURCE),
                ("inner/Cargo.toml", Self::INNER_MANIFEST),
                (Self::INNER, &inner),
            ],
        );
        project.locked();
        project
    }

    fn change(project: &Project, factor: i32) {
        fs::write(project.site.join(Self::INNER), Self::inner(factor))
            .expect("the change of the inner library");
    }
}

#[test]
fn the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed() {
    let project = Project::lay(
        "local-stopped",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"stopped-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nstoppedlib = { path = \"stoppedlib\" }\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    stoppedlib::value()\n}\n",
            ),
            (
                "stoppedlib/Cargo.toml",
                "[package]\nname = \"stoppedlib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "stoppedlib/src/lib.rs",
                "pub fn value() -> i32 {\n    1\n}\n",
            ),
        ],
    );
    project.locked();
    let gate = Gate::open();
    let live = project.serve(
        &["--analysis-limit", "2"],
        &[("RUSTERPRET_GATE", gate.address.as_str())],
    );
    let crafted = || -> Vec<PathBuf> {
        fs::read_dir(Live::CACHE)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path().join("locals"))
            .flat_map(|locals| fs::read_dir(locals).into_iter().flatten().flatten())
            .map(|entry| entry.path())
            .filter(|folder| {
                fs::read_dir(folder)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .any(|file| {
                        file.file_name()
                            .to_string_lossy()
                            .starts_with("libstoppedlib-")
                    })
            })
            .collect()
    };
    let earlier = crafted();
    thread::scope(|scope| {
        let asked = scope.spawn(|| live.get("/"));
        let held = loop {
            let held = gate.any();
            match held.page.starts_with("dependencies ") || held.page.starts_with("checking ") {
                true => held.release(),
                false => break held,
            }
        };
        let folders: Vec<PathBuf> = crafted()
            .into_iter()
            .filter(|folder| !earlier.contains(folder))
            .collect();
        assert_eq!(folders.len(), 1, "{folders:?}");
        let reply = asked.join().expect("the request");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (503, "compiler"),
            "{}",
            reply.body
        );
        assert!(
            reply
                .body
                .contains("was not prepared within the limit of 2 s"),
            "{}",
            reply.body
        );
        assert!(
            !folders[0].exists(),
            "the folder {} of the stopped analysis process stays\n{}",
            folders[0].display(),
            live.told()
        );
        drop(held);
    });
}

#[test]
fn a_local_library_named_by_an_absolute_path_answers_like_native_rust_and_is_refused_while_the_interface_is_on()
 {
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        let project = Local::project(&format!("local-absolute-{way}"));
        let absolute = project.site.join("mylib").display().to_string();
        project.manifest(&Local::origin("Cargo.toml").replace(
            "{ path = \"mylib\" }",
            &format!("{{ path = {absolute:?} }}"),
        ));
        project.locked();
        let native = project.native();
        assert_eq!(native, "1", "natively the absolute path works");
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        if way == "interface" {
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (501, "unsupported"),
                "{}",
                reply.body
            );
            assert!(
                reply
                    .body
                    .contains("a local library is named by an absolute path"),
                "{}",
                reply.body
            );
            continue;
        }
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "{}",
            live.told()
        );
        for step in [2, 3] {
            Local::change(&project, step);
            let native = project.native();
            let after = live.get("/");
            assert_eq!(
                (after.status, after.body.as_str()),
                (200, native.as_str()),
                "the body changed to `self.start + {step}`\n{}",
                live.told()
            );
        }
    }
    let project = Local::project("local-absolute-outside");
    let outside = project.directory.join("outside");
    fs::rename(project.site.join("mylib"), &outside).expect("the library outside the site");
    project.manifest(&Local::origin("Cargo.toml").replace(
        "{ path = \"mylib\" }",
        &format!("{{ path = {:?} }}", outside.display().to_string()),
    ));
    project.locked();
    assert_eq!(project.native(), "1", "natively a path outside works");
    Live::put(&outside.join("Cargo.toml"), b"invalid external manifest\n");
    let live = project.serve(&[], &[]);
    project.refused(&live, "a path dependency leads outside the served folder");
}

#[test]
fn a_module_of_a_local_library_that_is_written_after_the_first_request_is_found_at_the_next() {
    let project = Local::project("local-module");
    let library = Local::origin(Local::LIBRARY);
    fs::write(
        project.site.join(Local::LIBRARY),
        format!(
            "mod extra;\n\n{}",
            library.replace("self.start + 1", "self.start + extra::step()")
        ),
    )
    .expect("the library with a module");
    let live = project.serve(&[], &[]);
    let missing = live.get("/");
    assert_eq!(
        (missing.status, missing.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        missing.body
    );
    assert!(missing.body.contains("error[E0583]"), "{}", missing.body);
    Live::put(
        &project.site.join("mylib/src/extra.rs"),
        b"pub fn step() -> i32 {\n    5\n}\n",
    );
    let found = live.get("/");
    assert_eq!(
        (found.status, found.body.as_str()),
        (200, project.native().as_str()),
        "{}",
        live.told()
    );
    Live::put(
        &project.site.join("mylib/src/extra.rs"),
        b"pub fn step() -> i32 {\n    6\n}\n",
    );
    let changed = live.get("/");
    assert_eq!(
        (changed.status, changed.body.as_str()),
        (200, "6"),
        "{}",
        live.told()
    );
}

#[test]
fn while_the_interface_is_on_the_compiler_reads_the_files_of_a_local_library_only_where_the_interface_reaches()
 {
    let library = "pub fn value() -> i32 {\n    include_str!(\"../../.secret\").len() as i32\n}\n";
    for (options, suffix) in [(&[][..], "plain"), (&["--api"][..], "interface")] {
        let project = Local::project(&format!("local-wall-{suffix}"));
        fs::write(project.site.join(Local::LIBRARY), library).expect("the library");
        Live::put(&project.site.join(".secret"), b"hidden-words");
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        match suffix {
            "plain" => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, project.native().as_str()),
                "{}",
                live.told()
            ),
            _ => {
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, "diagnostic"),
                    "{}",
                    reply.body
                );
                assert!(reply.body.contains("It was not shown: "), "{}", reply.body);
                assert!(!reply.body.contains("hidden-words"), "{}", reply.body);
            }
        }
    }
}

#[test]
fn an_unused_dependency_under_deny_of_its_lint_answers_as_cargo_run_in_a_page_and_in_a_local_library()
 {
    let project = Project::lay(
        "local-unused",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"unused-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nquietlib = { path = \"quietlib\" }\nstrsim = \"=0.11.1\"\n",
            ),
            (
                "index.rs",
                "#![deny(unused_crate_dependencies)]\n\npub fn run() -> i32 {\n    quietlib::value()\n}\n",
            ),
            (
                "src/main.rs",
                "fn main() {\n    println!(\"{}\", unused_page::run());\n}\n",
            ),
            ("rust-toolchain.toml", &Local::origin("rust-toolchain.toml")),
            (
                "quietlib/Cargo.toml",
                "[package]\nname = \"quietlib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nstrsim = \"=0.11.1\"\n",
            ),
            (
                "quietlib/src/lib.rs",
                "#![forbid(unused_crate_dependencies)]\n\npub fn value() -> i32 {\n    7\n}\n",
            ),
        ],
    );
    project.locked();
    let native = project.native();
    assert_eq!(native, "7", "natively cargo keeps the lint from failing");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let reply = live.api("run", r#"{"page":"/"}"#);
    assert_eq!(reply.status, 200, "{}", reply.body);
    let result = Parsed::parse(&reply.body);
    assert_eq!(
        Section::answer(&result),
        (200, native),
        "{}\n{}",
        reply.body,
        live.told()
    );
    let items = result.get("diagnostics").get("items").items();
    assert!(items.is_empty(), "{items:?}");
    let told = live.told();
    assert!(!told.contains("is unused in crate"), "{told}");
}

#[test]
fn a_local_library_that_turns_on_an_unstable_feature_of_the_compiler_answers_like_native_rust_as_a_page_does()
 {
    let project = Local::project("local-feature");
    fs::write(
        project.site.join(Local::LIBRARY),
        format!(
            "#![feature(rustc_attrs)]\n\n{}",
            Local::origin(Local::LIBRARY)
        ),
    )
    .expect("the library with a feature of the compiler");
    let native = project.native();
    assert_eq!(native, "1", "natively the pinned nightly takes the feature");
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, native.as_str()),
        "{}",
        live.told()
    );
}

type Change<'a> = (&'a str, Option<&'a str>);

struct Reshape {
    project: Project,
    live: Live,
}

impl Reshape {
    const TOP: &'static str = "[package]\nname = \"reshape-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nshaped = { path = \"shaped\" }\n";
    const PAGE: &'static str = "pub fn run() -> i32 {\n    shaped::value()\n}\n";
    const MAIN: &'static str = "fn main() {\n    println!(\"{}\", reshape_page::run());\n}\n";
    const SHAPED: &'static str =
        "[package]\nname = \"shaped\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    const LIBRARY: &'static str = "shaped/src/lib.rs";
    const ONE: &'static str = "pub fn value() -> i32 {\n    1\n}\n";
    const MODULE: &'static str = "mod a;\n\npub fn value() -> i32 {\n    a::v()\n}\n";

    fn valued(value: i32) -> String {
        format!("pub fn v() -> i32 {{\n    {value}\n}}\n")
    }

    fn open(name: &str, files: &[(&str, &str)]) -> Reshape {
        let toolchain = Local::origin("rust-toolchain.toml");
        let mut laid = vec![
            ("Cargo.toml", Self::TOP),
            ("index.rs", Self::PAGE),
            ("src/main.rs", Self::MAIN),
            ("rust-toolchain.toml", toolchain.as_str()),
            ("shaped/Cargo.toml", Self::SHAPED),
            (Self::LIBRARY, Self::ONE),
        ];
        laid.extend_from_slice(files);
        let project = Project::lay(name, &laid);
        project.locked();
        let live = project.serve(&[], &[]);
        Reshape { project, live }
    }

    fn put(&self, file: &str, content: Option<&str>) {
        let path = self.project.site.join(file);
        match content {
            Some(content) => Live::put(&path, content.as_bytes()),
            None => {
                let _ = fs::remove_file(&path);
            }
        }
    }

    fn native(&self) -> Option<String> {
        let target = self.project.directory.join("native").display().to_string();
        let output = self.project.cargo(&[
            "run",
            "--locked",
            "--offline",
            "-q",
            "--target-dir",
            &target,
        ]);
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    fn compared(&self, step: &str) -> Option<String> {
        let native = self.native();
        let reply = self.live.get("/");
        match &native {
            Some(value) => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, value.as_str()),
                "{step}\n{}",
                self.live.told()
            ),
            None => assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (500, "diagnostic"),
                "{step}: natively the project does not compile\n{}",
                reply.body
            ),
        }
        native
    }

    fn walked(&self, steps: &[(&str, &[Change], Option<&str>)]) {
        for (step, changes, expected) in steps {
            for (file, content) in *changes {
                self.put(file, *content);
            }
            assert_eq!(
                self.compared(step).as_deref(),
                *expected,
                "{step}: what cargo run gives"
            );
        }
    }
}

#[test]
fn a_library_that_takes_a_module_back_and_then_changes_it_answers_like_native_rust() {
    let shape = Reshape::open("local-take-back", &[]);
    let (ten, twenty) = (Reshape::valued(10), Reshape::valued(20));
    shape.walked(&[
        ("1: value is 1", &[], Some("1")),
        (
            "2: a module a with 10",
            &[
                ("shaped/src/a.rs", Some(&ten)),
                (Reshape::LIBRARY, Some(Reshape::MODULE)),
            ],
            Some("10"),
        ),
        (
            "3: value is 1 again, a.rs stays",
            &[(Reshape::LIBRARY, Some(Reshape::ONE))],
            Some("1"),
        ),
        (
            "4: a.rs with 20, the module again",
            &[
                ("shaped/src/a.rs", Some(&twenty)),
                (Reshape::LIBRARY, Some(Reshape::MODULE)),
            ],
            Some("20"),
        ),
    ]);
}

#[test]
fn a_library_that_takes_back_a_module_named_by_path_an_included_file_or_a_missing_file_answers_like_native_rust()
 {
    let (ten, twenty) = (Reshape::valued(10), Reshape::valued(20));
    let pathed = "#[path = \"parts/x.rs\"]\nmod a;\n\npub fn value() -> i32 {\n    a::v()\n}\n";
    let shape = Reshape::open("local-take-back-path", &[]);
    shape.walked(&[
        ("1", &[], Some("1")),
        (
            "2: #[path] to parts/x.rs with 10",
            &[
                ("shaped/src/parts/x.rs", Some(&ten)),
                (Reshape::LIBRARY, Some(pathed)),
            ],
            Some("10"),
        ),
        ("3", &[(Reshape::LIBRARY, Some(Reshape::ONE))], Some("1")),
        (
            "4: parts/x.rs with 20",
            &[
                ("shaped/src/parts/x.rs", Some(&twenty)),
                (Reshape::LIBRARY, Some(pathed)),
            ],
            Some("20"),
        ),
        (
            "5: parts/x.rs with 10 alone",
            &[("shaped/src/parts/x.rs", Some(&ten))],
            Some("10"),
        ),
    ]);
    drop(shape);

    let included =
        "pub fn value() -> i32 {\n    include_str!(\"n.txt\").trim().parse().unwrap()\n}\n";
    let shape = Reshape::open("local-take-back-include", &[]);
    shape.walked(&[
        ("1", &[], Some("1")),
        (
            "2: include_str! of n.txt with 10",
            &[
                ("shaped/src/n.txt", Some("10\n")),
                (Reshape::LIBRARY, Some(included)),
            ],
            Some("10"),
        ),
        ("3", &[(Reshape::LIBRARY, Some(Reshape::ONE))], Some("1")),
        (
            "4: n.txt with 20",
            &[
                ("shaped/src/n.txt", Some("20\n")),
                (Reshape::LIBRARY, Some(included)),
            ],
            Some("20"),
        ),
        (
            "5: n.txt with 10 alone",
            &[("shaped/src/n.txt", Some("10\n"))],
            Some("10"),
        ),
    ]);
    drop(shape);

    let shape = Reshape::open("local-take-back-missing", &[]);
    shape.walked(&[
        ("1", &[], Some("1")),
        (
            "2: the module a without a.rs",
            &[(Reshape::LIBRARY, Some(Reshape::MODULE))],
            None,
        ),
        (
            "3: a.rs with 10",
            &[("shaped/src/a.rs", Some(&ten))],
            Some("10"),
        ),
        ("4", &[(Reshape::LIBRARY, Some(Reshape::ONE))], Some("1")),
        (
            "5: a.rs with 20, the module again",
            &[
                ("shaped/src/a.rs", Some(&twenty)),
                (Reshape::LIBRARY, Some(Reshape::MODULE)),
            ],
            Some("20"),
        ),
    ]);
}

#[test]
fn an_inner_library_that_takes_a_module_back_under_an_outer_one_answers_like_native_rust() {
    let (ten, twenty) = (Reshape::valued(10), Reshape::valued(20));
    let outer = "[package]\nname = \"shaped\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ninner = { path = \"../inner\" }\n";
    let shape = Reshape::open(
        "local-take-back-inner",
        &[
            ("shaped/Cargo.toml", outer),
            (
                Reshape::LIBRARY,
                "pub fn value() -> i32 {\n    inner::value() + 1000\n}\n",
            ),
            (
                "inner/Cargo.toml",
                "[package]\nname = \"inner\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("inner/src/lib.rs", Reshape::ONE),
        ],
    );
    shape.walked(&[
        ("1", &[], Some("1001")),
        (
            "2: the inner library takes a module a with 10",
            &[
                ("inner/src/a.rs", Some(&ten)),
                ("inner/src/lib.rs", Some(Reshape::MODULE)),
            ],
            Some("1010"),
        ),
        (
            "3",
            &[("inner/src/lib.rs", Some(Reshape::ONE))],
            Some("1001"),
        ),
        (
            "4: inner a.rs with 20",
            &[
                ("inner/src/a.rs", Some(&twenty)),
                ("inner/src/lib.rs", Some(Reshape::MODULE)),
            ],
            Some("1020"),
        ),
    ]);
}

#[test]
fn random_changes_of_the_files_of_a_local_library_answer_like_native_rust() {
    const MODULES: [&str; 3] = ["a", "b", "c"];
    let seed = Random::setting("RUSTERPRET_SEED", 20_261_205);
    let steps = (Random::rounds() / 100).max(80);
    let mut random = Random(seed);
    let shape = Reshape::open("local-random", &[]);
    let render = |enabled: &[bool; 3]| {
        let mut text = String::new();
        for (module, on) in MODULES.iter().zip(enabled) {
            if *on {
                text.push_str(&format!("mod {module};\n"));
            }
        }
        text.push_str("\npub fn value() -> i32 {\n    1");
        for (module, on) in MODULES.iter().zip(enabled) {
            if *on {
                text.push_str(&format!(" + {module}::v()"));
            }
        }
        text.push_str("\n}\n");
        text
    };
    let (mut files, mut enabled): ([Option<i32>; 3], [bool; 3]) = ([None; 3], [false; 3]);
    let mut history = vec![(files, enabled)];
    shape.put(Reshape::LIBRARY, Some(&render(&enabled)));
    for step in 0..steps {
        let (before, was) = (files, enabled);
        let module = random.below(3) as usize;
        let value = random.below(1_000) as i32;
        match random.below(5) {
            0 if files[module].is_some() => files[module] = Some(value),
            2 if files[module].is_some() => files[module] = None,
            3 if files[module].is_none() => files[module] = Some(value),
            4 => (files, enabled) = history[random.below(history.len() as u64) as usize],
            _ => enabled[module] = !enabled[module],
        }
        for (index, module) in MODULES.iter().enumerate() {
            if files[index] != before[index] {
                let text = files[index].map(Reshape::valued);
                shape.put(&format!("shaped/src/{module}.rs"), text.as_deref());
            }
        }
        if enabled != was {
            shape.put(Reshape::LIBRARY, Some(&render(&enabled)));
        }
        history.push((files, enabled));
        shape.compared(&format!(
            "seed {seed}, step {step} of {steps}: files {files:?}, modules {enabled:?}"
        ));
    }
}

#[test]
fn a_change_of_a_local_library_adds_nothing_to_the_library_functions_an_analysis_process_keeps() {
    let project = Local::project("local-kept");
    let live = project.serve(&[], &[]);
    for step in 1..=6 {
        Local::change(&project, step);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.clone()),
            (200, step.to_string()),
            "{}",
            live.told()
        );
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut told = live.told();
    while told.matches("prepared index.rs version").count() < 6 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
        told = live.told();
    }
    let kept: Vec<&str> = told
        .lines()
        .filter(|line| line.starts_with("prepared index.rs version"))
        .filter_map(|line| line.split("(ready, ").nth(1))
        .filter_map(|rest| rest.split(" library functions kept").next())
        .collect();
    assert_eq!(kept.len(), 6, "{told}");
    assert!(
        kept[1..].iter().all(|count| *count == kept[1]),
        "the library functions kept grew with the changes of the library: {kept:?}\n{told}"
    );
}

#[test]
fn a_module_file_that_the_compiler_found_twice_and_that_is_then_removed_is_seen_in_a_page_and_in_a_library()
 {
    let both = "mod a;\n\npub fn value() -> i32 {\n    a::v()\n}\n";
    let shape = Reshape::open(
        "local-twice",
        &[
            (Reshape::LIBRARY, both),
            ("shaped/src/a.rs", &Reshape::valued(5)),
            ("shaped/src/a/mod.rs", &Reshape::valued(6)),
        ],
    );
    shape.walked(&[
        ("1: a.rs and a/mod.rs in the library", &[], None),
        (
            "2: a/mod.rs removed",
            &[("shaped/src/a/mod.rs", None)],
            Some("5"),
        ),
    ]);
    drop(shape);

    let page = "mod a;\n\npub fn run() -> i32 {\n    a::v() + shaped::value()\n}\n";
    let shape = Reshape::open(
        "local-twice-page",
        &[("index.rs", page), ("a.rs", &Reshape::valued(5))],
    );
    assert_eq!(
        shape.compared("a.rs before the second file").as_deref(),
        Some("6")
    );

    shape.put("a/mod.rs", Some(&Reshape::valued(6)));
    let target = shape.project.directory.join("native-ambiguous");
    let native = shape.project.cargo(&[
        "run",
        "--locked",
        "--offline",
        "-q",
        "--target-dir",
        target.to_str().expect("native target"),
    ]);
    assert!(
        !native.status.success()
            && String::from_utf8_lossy(&native.stderr).contains("error[E0761]"),
        "{}",
        String::from_utf8_lossy(&native.stderr)
    );
    let both = shape.live.get("/");
    assert_eq!(
        (both.status, both.header("x-rusterpret-error")),
        (500, "diagnostic")
    );
    assert!(both.body.contains("error[E0761]"), "{}", both.body);

    shape.put("a/mod.rs", None);
    assert_eq!(
        shape
            .compared("a.rs after the second file was removed")
            .as_deref(),
        Some("6")
    );
}

#[test]
fn a_build_script_that_appears_later_in_a_local_library_or_the_package_of_the_page_is_refused_and_nothing_runs()
 {
    let script = "fn main() {\n    if let Some(path) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        let _ = std::fs::write(path, \"the build script ran\");\n    }\n}\n";
    let project = Local::project("local-later-script");
    let live = project.serve(&[], &[]);
    let first = live.get("/");
    assert_eq!(
        (first.status, first.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    for (folder, named) in [
        ("mylib", "mylib 0.1.0 has a build script"),
        ("", "local-page 0.1.0 has a build script"),
    ] {
        let file = project.site.join(folder).join("build.rs");
        Live::put(&file, script.as_bytes());
        project.refused(&live, named);
        fs::remove_file(&file).expect("the build script removed");
        let again = live.get("/");
        assert_eq!(
            (again.status, again.body.as_str()),
            (200, "1"),
            "{folder}: without the build script\n{}",
            live.told()
        );
    }
    let page_script = project.site.join("build.rs");
    Live::put(&page_script, script.as_bytes());
    assert_eq!(project.native(), "1", "Cargo runs the page build script");
    assert_eq!(
        fs::read_to_string(&project.mark).as_deref().ok(),
        Some("the build script ran")
    );
    fs::remove_file(page_script).expect("the page build script removed");
    fs::remove_file(&project.mark).expect("the control marker removed");

    Live::put(&project.site.join("mylib/build.rs"), script.as_bytes());
    project.control();
}

#[test]
fn a_link_to_a_library_outside_is_refused_before_cargo_reads_its_manifest() {
    for trap in ["invalid", "pipe"] {
        let project = Local::project(&format!("local-link-outside-{trap}"));
        let outside = project.directory.join("outside");
        fs::rename(project.site.join("mylib"), &outside).expect("a library outside the site");
        std::os::unix::fs::symlink(&outside, project.site.join("mylib")).expect("a link outside");
        project.locked();
        assert_eq!(project.native(), "1", "Cargo follows the original link");
        let manifest = outside.join("Cargo.toml");
        match trap {
            "pipe" => {
                fs::remove_file(&manifest).expect("the manifest outside removed");
                let made = Command::new("mkfifo")
                    .arg(&manifest)
                    .status()
                    .expect("mkfifo must run");
                assert!(made.success(), "a named pipe in the place of the manifest");
            }
            _ => Live::put(&manifest, b"invalid external manifest\n"),
        }
        let started = Instant::now();
        let live = project.serve(&[], &[]);
        project.refused(&live, "a path dependency leads outside the served folder");
        assert!(
            started.elapsed() < Gate::PATIENCE,
            "{trap}: a reader of the manifest outside would wait for a writer of the pipe"
        );
        let told = live.told();
        assert!(
            !told.contains("invalid external manifest") && !told.contains("failed to parse"),
            "{trap}: cargo read the manifest outside\n{told}"
        );
    }
}

#[test]
fn a_new_version_of_a_local_library_gets_the_lockfile_cargo_run_writes_and_the_same_server_answers()
{
    let newer = |project: &Project| {
        fs::write(
            project.site.join("mylib/Cargo.toml"),
            Local::origin("mylib/Cargo.toml").replace("version = \"0.1.0\"", "version = \"0.2.0\""),
        )
        .expect("the new version of the library");
    };
    let twin = Local::project("local-version-twin");
    newer(&twin);
    let target = twin.directory.join("native-unlocked");
    let native = Project::succeeded(twin.cargo(&[
        "run",
        "--offline",
        "-q",
        "--target-dir",
        target.to_str().expect("the folder of the native program"),
    ]));
    assert_eq!(native, "1", "natively cargo run writes the lockfile itself");
    let expected = fs::read(twin.site.join("Cargo.lock")).expect("the lockfile cargo run wrote");
    assert_ne!(
        expected,
        Local::origin("Cargo.lock").into_bytes(),
        "the control: cargo run changed the lockfile"
    );

    let project = Local::project("local-version");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let before = live.get("/");
    assert_eq!(
        (before.status, before.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    newer(&project);
    let after = live.get("/");
    assert_eq!(
        (after.status, after.body.as_str()),
        (200, native.as_str()),
        "without a restart and without a run of cargo by hand\n{}\n{}",
        after.body,
        live.told()
    );
    assert_eq!(
        fs::read(project.site.join("Cargo.lock")).expect("the lockfile"),
        expected,
        "the lockfile is the one cargo run writes, byte for byte"
    );
    let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
    let written: Vec<String> = described
        .get("dependencies")
        .get("written")
        .items()
        .iter()
        .map(|file| file.text().to_owned())
        .collect();
    assert_eq!(
        written,
        ["Cargo.lock"],
        "describe names the file Rusterpret wrote"
    );
    assert!(
        live.told().contains("Cargo.lock anew, as cargo run does"),
        "the log says that Rusterpret wrote the file\n{}",
        live.told()
    );
    let left: Vec<String> = fs::read_dir(&project.site)
        .expect("the served folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("rusterpret"))
        .collect();
    assert_eq!(
        left,
        Vec::<String>::new(),
        "no temporary file stays beside Cargo.lock"
    );
    project.checked();
}

#[test]
fn a_cargo_that_hangs_ends_at_its_own_limit_and_the_next_request_prepares_again() {
    let project = Orphan::held("cargo-limit");
    let orphan = Orphan::new(&project);
    let live = orphan.serve(
        &project,
        &["--analysis-limit", "30", "--cargo-limit", "2"],
        &[],
    );
    let started = Instant::now();
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (503, "compiler"),
        "{}",
        reply.body
    );
    assert!(
        reply
            .body
            .contains("a call of cargo ran longer than the limit of 2 s and was ended"),
        "{}",
        reply.body
    );
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "the request waited for the limit of the analysis, not for the one of cargo"
    );
    if Orphan::watched() {
        let helpers = || -> Vec<String> {
            orphan
                .left()
                .into_iter()
                .filter(|line| line.contains("/bin/cargo") || line.contains("/bin/sh"))
                .collect()
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        while !helpers().is_empty() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(
            helpers(),
            Vec::<String>::new(),
            "cargo outlived its limit while the server runs"
        );
    }
    let ended = live
        .told()
        .matches("ran longer than the limit of 2 s")
        .count();
    let again = live.get("/");
    assert_eq!(again.status, 503, "{}", again.body);
    let told = live.told();
    assert!(
        told.matches("ran longer than the limit of 2 s").count() > ended,
        "the next request prepared the dependencies again\n{told}"
    );
}

#[test]
fn a_configuration_of_cargo_that_takes_in_other_files_is_refused_before_cargo_reads_them() {
    let control = Local::project("include-control");
    Live::put(
        &control.site.join(".cargo/config.toml"),
        b"include = [\"extra.toml\"]\n",
    );
    Live::put(&control.site.join(".cargo/extra.toml"), b"[build]\n");
    assert_eq!(
        control.native(),
        "1",
        "the control: cargo itself takes the included file"
    );
    for (case, config, included, home) in [
        (
            "inside",
            "include = [\"extra.toml\"]\n",
            "site/.cargo/extra.toml",
            false,
        ),
        (
            "outside",
            "include = [\"../../extra.toml\"]\n",
            "extra.toml",
            false,
        ),
        (
            "table",
            "[[include]]\npath = \"extra.toml\"\n",
            "site/.cargo/extra.toml",
            false,
        ),
        (
            "quoted",
            "\"include\" = \"extra.toml\"\n",
            "site/.cargo/extra.toml",
            false,
        ),
        (
            "home",
            "include = [\"extra.toml\"]\n",
            "cargo-home/extra.toml",
            true,
        ),
    ] {
        for kind in ["pipe", "file"] {
            let project = Local::project(&format!("include-{case}-{kind}"));
            let orphan = Orphan::new(&project);
            match home {
                true => {
                    let place = project.home.join("config.toml");
                    let kept = fs::read_to_string(&place).expect("the configuration of the test");
                    fs::write(&place, format!("{config}{kept}")).expect("the configuration");
                }
                false => Live::put(&project.site.join(".cargo/config.toml"), config.as_bytes()),
            }
            let named = project.directory.join(included);
            match kind {
                "pipe" => Orphan::pipe(&named),
                _ => Live::put(&named, b"[build]\n"),
            }
            let started = Instant::now();
            let live = orphan.serve(&project, &["--analysis-limit", "30"], &[]);
            Flagged::refused(&live, &format!("{case} {kind}"), "names `include`");
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "{case} {kind}: cargo waited at the included file"
            );
            drop(live);
            if Orphan::watched() {
                assert_eq!(
                    orphan.gone(),
                    Vec::<String>::new(),
                    "{case} {kind}: a process outlived the server"
                );
            }
        }
    }
}

#[test]
fn the_lockfile_is_written_anew_also_for_a_library_whose_source_has_a_place_of_its_own() {
    let shaped = |name: &str| {
        let project = Local::project(name);
        fs::create_dir_all(project.site.join("mylib/code")).expect("a folder");
        fs::rename(
            project.site.join(Local::LIBRARY),
            project.site.join("mylib/code/own.rs"),
        )
        .expect("the source of the library moved");
        let manifest = format!(
            "{}\n[lib]\npath = \"code/own.rs\"\n",
            Local::origin("mylib/Cargo.toml")
        );
        Live::put(&project.site.join("mylib/Cargo.toml"), manifest.as_bytes());
        (project, manifest)
    };
    let (twin, manifest) = shaped("local-version-shaped-twin");
    let newer = manifest.replace("version = \"0.1.0\"", "version = \"0.2.0\"");
    Live::put(&twin.site.join("mylib/Cargo.toml"), newer.as_bytes());
    let target = twin.directory.join("native-unlocked");
    let native = Project::succeeded(twin.cargo(&[
        "run",
        "--offline",
        "-q",
        "--target-dir",
        target.to_str().expect("the folder of the native program"),
    ]));
    let expected = fs::read(twin.site.join("Cargo.lock")).expect("the lockfile cargo run wrote");

    let (project, _) = shaped("local-version-shaped");
    let live = project.serve(&[], &[]);
    let before = live.get("/");
    assert_eq!(
        (before.status, before.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    Live::put(&project.site.join("mylib/Cargo.toml"), newer.as_bytes());
    let after = live.get("/");
    assert_eq!(
        (after.status, after.body.as_str()),
        (200, native.as_str()),
        "{}\n{}",
        after.body,
        live.told()
    );
    assert_eq!(
        fs::read(project.site.join("Cargo.lock")).expect("the lockfile"),
        expected
    );
}

#[test]
fn a_file_of_cargo_larger_than_the_most_that_is_read_is_refused_and_not_taken_into_memory() {
    for (case, place) in [
        ("configuration", "site/.cargo/config.toml"),
        ("lockfile", "site/Cargo.lock"),
        ("manifest-above", "Cargo.toml"),
    ] {
        let project = Local::project(&format!("large-{case}"));
        let path = project.directory.join(place);
        let kept = fs::read(&path).ok();
        fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
        let file = fs::File::create(&path).expect("the large file");
        file.set_len(400 * 1024 * 1024).expect("its length");
        drop(file);
        let live = project.serve(&[], &[]);
        let started = Instant::now();
        Flagged::refused(&live, case, "is larger than 16 MiB");
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{case}: the answer took as long as reading the file"
        );
        #[cfg(not(target_os = "linux"))]
        eprintln!(
            "memory part not run on this platform: the peak of the server is read from /proc"
        );
        #[cfg(target_os = "linux")]
        {
            let status = fs::read_to_string(format!("/proc/{}/status", live.child.id()))
                .expect("the status of the server");
            let peak: u64 = status
                .lines()
                .find_map(|line| line.strip_prefix("VmHWM:"))
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|number| number.parse().ok())
                .expect("the peak of the memory");
            assert!(
                peak < 200 * 1024,
                "{case}: the server took {peak} kB, so it read the file of 400 MiB"
            );
        }
        match kept {
            Some(bytes) => fs::write(&path, bytes).expect("the file as it was"),
            None => fs::remove_file(&path).expect("the large file removed"),
        }
        let back = live.get("/");
        assert_eq!(
            (back.status, back.body.as_str()),
            (200, "1"),
            "{case}: {}",
            live.told()
        );
    }
}

#[test]
fn a_directory_source_with_what_is_no_file_is_refused_before_cargo_reads_it() {
    for (case, file) in [
        ("manifest", "strsim-0.11.1/Cargo.toml"),
        ("checksums", "strsim-0.11.1/.cargo-checksum.json"),
    ] {
        for relative in [false, true] {
            let project = Project::copied(&format!("source-{case}-{relative}"));
            let orphan = Orphan::new(&project);
            let vendor = project.directory.join("vendor");
            Project::mirrored(
                &Path::new(Project::CRATES).join("strsim-0.11.1"),
                &vendor.join("strsim-0.11.1"),
            );
            let named = match relative {
                true => String::from("vendor"),
                false => vendor.display().to_string(),
            };
            Live::put(
                &project.home.join("config.toml"),
                format!(
                    "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = {named:?}\n"
                )
                .as_bytes(),
            );
            assert_eq!(
                project.native(),
                Project::copied(&format!("source-{case}-{relative}-twin")).native(),
                "the control: cargo takes the directory source"
            );
            Orphan::pipe(&vendor.join(file));
            let started = Instant::now();
            let live = orphan.serve(&project, &["--analysis-limit", "30"], &[]);
            Flagged::refused(
                &live,
                &format!("{case} {relative}"),
                "is not a regular file",
            );
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "{case} {relative}: cargo waited at the pipe in the directory source"
            );
            drop(live);
            if Orphan::watched() {
                assert_eq!(
                    orphan.gone(),
                    Vec::<String>::new(),
                    "{case} {relative}: a process outlived the server"
                );
            }
        }
    }
}

#[test]
fn a_folder_in_the_place_of_a_file_of_cargo_answers_like_native_rust_and_its_removal_is_followed() {
    for place in [
        "site/.cargo/config.toml",
        "site/.cargo/config",
        ".cargo/config.toml",
        ".cargo/config",
        "site/Cargo.lock",
    ] {
        let project = Local::project(&format!("folder-{}", place.replace(['/', '.'], "-")));
        let path = project.directory.join(place);
        let kept = fs::read(&path).ok();
        let _ = fs::remove_file(&path);
        fs::create_dir_all(&path).expect("a folder in the place of the file");
        let native = project.cargo(&["run", "--offline", "-q", "--target-dir", "native"]);
        assert!(
            !native.status.success(),
            "{place}: natively cargo does not take a folder there"
        );
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{place}: {}",
            reply.body
        );
        let told = String::from_utf8_lossy(&native.stderr).into_owned();
        for part in ["Is a directory", place.rsplit('/').next().unwrap_or(place)] {
            assert!(told.contains(part), "{place}: natively {part}\n{told}");
            assert!(reply.body.contains(part), "{place}: {part}\n{}", reply.body);
        }
        fs::remove_dir(&path).expect("the folder removed");
        if let Some(bytes) = kept {
            fs::write(&path, bytes).expect("the file as it was");
        }
        assert_eq!(project.native(), "1", "{place}: natively after the removal");
        let back = live.get("/");
        assert_eq!(
            (back.status, back.body.as_str()),
            (200, "1"),
            "{place}: the same server after the removal\n{}",
            live.told()
        );
    }
}

#[test]
fn every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state() {
    use std::os::unix::fs::symlink;
    let sorts = [
        "missing", "file", "folder", "pipe", "dangling", "loop", "large",
    ];
    let project = Local::project("config-sorts");
    let path = project.site.join(".cargo/config.toml");
    fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
    let set = |sort: &str| {
        match fs::symlink_metadata(&path) {
            Ok(found) if found.is_dir() => fs::remove_dir(&path).expect("the folder removed"),
            Ok(_) => fs::remove_file(&path).expect("the entry removed"),
            Err(_) => {}
        }
        match sort {
            "file" => Live::put(&path, b"[build]\n"),
            "folder" => fs::create_dir(&path).expect("a folder"),
            "pipe" => Orphan::pipe(&path),
            "dangling" => symlink("nowhere", &path).expect("a link to nothing"),
            "loop" => symlink(&path, &path).expect("a link to itself"),
            "large" => fs::File::create(&path)
                .and_then(|file| file.set_len(17 * 1024 * 1024))
                .expect("a large file"),
            _ => {}
        }
    };
    let live = project.serve(&[], &[]);
    let count = || live.told().matches("preparing the dependencies of").count();
    for from in sorts {
        for to in sorts {
            if from == to {
                continue;
            }
            set(from);
            let _ = live.get("/");
            live.logged("GET / ->");
            let before = count();
            set(to);
            let _ = live.get("/");
            live.logged("GET / ->");
            assert!(
                count() > before,
                "from {from} to {to}: the server took it for the same state\n{}",
                live.told()
            );
        }
    }
    set("missing");
    let back = live.get("/");
    assert_eq!(
        (back.status, back.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
}

#[test]
fn a_missing_lockfile_is_written_as_cargo_run_writes_it_and_the_same_server_answers() {
    let bare = |name: &str| {
        Project::lay(
            name,
            &[
                (
                    "Cargo.toml",
                    "[package]\nname = \"bare-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n",
                ),
                ("index.rs", "pub fn run() -> i32 {\n    5\n}\n"),
                (
                    "src/main.rs",
                    "fn main() {\n    println!(\"{}\", bare_page::run());\n}\n",
                ),
            ],
        )
    };
    let laid = |case: &str, name: &str| match case {
        "bare" => bare(name),
        "local" => Local::project(name),
        _ => Project::copied(name),
    };
    for case in ["bare", "local", "crate"] {
        let twin = laid(case, &format!("lock-missing-{case}-twin"));
        let _ = fs::remove_file(twin.site.join("Cargo.lock"));
        let target = twin.directory.join("native-unlocked");
        let native = Project::succeeded(twin.cargo(&[
            "run",
            "--offline",
            "-q",
            "--target-dir",
            target.to_str().expect("the folder of the native program"),
        ]));
        let expected =
            fs::read(twin.site.join("Cargo.lock")).expect("the lockfile cargo run wrote");

        let project = laid(case, &format!("lock-missing-{case}"));
        let lock = project.site.join("Cargo.lock");
        let _ = fs::remove_file(&lock);
        let live = project.serve(&["--api"], &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "{case}: {}\n{}",
            reply.body,
            live.told()
        );
        assert_eq!(
            fs::read(&lock).expect("the lockfile"),
            expected,
            "{case}: the lockfile is the one cargo run writes, byte for byte"
        );
        let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
        let written: Vec<String> = described
            .get("dependencies")
            .get("written")
            .items()
            .iter()
            .map(|file| file.text().to_owned())
            .collect();
        assert_eq!(written, ["Cargo.lock"], "{case}: describe names the file");
        let left: Vec<String> = fs::read_dir(&project.site)
            .expect("the served folder")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains("rusterpret"))
            .collect();
        assert_eq!(left, Vec::<String>::new(), "{case}: a temporary file stays");
        fs::remove_file(&lock).expect("the lockfile removed again");
        let again = live.get("/");
        assert_eq!(
            (again.status, again.body.as_str()),
            (200, native.as_str()),
            "{case}: removed while the server runs\n{}",
            live.told()
        );
        assert_eq!(
            fs::read(&lock).expect("the lockfile"),
            expected,
            "{case}: again"
        );
    }
}

#[test]
fn a_missing_lockfile_that_needs_the_network_is_not_written_and_the_answer_says_why() {
    let project = Local::project("lock-missing-network");
    let lock = project.site.join("Cargo.lock");
    fs::remove_file(&lock).expect("the lockfile removed");
    project.manifest(&format!(
        "{}rusterpret-not-in-the-vendored-source = \"=9.9.9\"\n",
        Local::origin("Cargo.toml")
    ));
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    for part in ["has no Cargo.lock beside it", "cargo generate-lockfile"] {
        assert!(reply.body.contains(part), "{part}\n{}", reply.body);
    }
    assert!(
        fs::symlink_metadata(&lock).is_err(),
        "a lockfile was written"
    );
    let left: Vec<String> = fs::read_dir(&project.site)
        .expect("the served folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("rusterpret"))
        .collect();
    assert_eq!(left, Vec::<String>::new(), "a temporary file stays");
}

struct Cold {
    base: PathBuf,
    home: PathBuf,
    cache: PathBuf,
    site: PathBuf,
    mark: PathBuf,
    wrap: PathBuf,
    runs: std::cell::Cell<u32>,
}

impl Cold {
    const PAGE: &'static str = "pub fn run() -> i32 {\n    let total: i32 = (1..=4).map(|step| step * step).sum();\n    total + 12\n}\n";

    fn new(name: &str) -> Cold {
        use std::os::unix::fs::PermissionsExt;
        let base = Live::directory(name);
        let home = base.join("home");
        let cold = Cold {
            cache: home.join(".cache/rusterpret"),
            site: base.join("site"),
            mark: base.join("mark"),
            wrap: base.join("wrap.sh"),
            home,
            base,
            runs: std::cell::Cell::new(0),
        };
        Live::put(&cold.site.join("index.rs"), Self::PAGE.as_bytes());
        Live::put(
            &cold.wrap,
            format!(
                "#!/bin/sh\necho ran >> {:?}\nexec \"$@\"\n",
                cold.mark.display().to_string()
            )
            .as_bytes(),
        );
        fs::set_permissions(&cold.wrap, fs::Permissions::from_mode(0o755)).expect("the mode");
        fs::create_dir_all(&cold.home).expect("the home");
        cold
    }

    fn emptied(&self) {
        let _ = fs::remove_dir_all(&self.cache);
        let _ = fs::remove_file(&self.mark);
    }

    fn cleared(&self) {
        let place = self.home.join(".cargo");
        match fs::symlink_metadata(place.join("config.toml")) {
            Ok(found) if found.is_dir() => {
                let _ = fs::remove_dir_all(place.join("config.toml"));
            }
            Ok(_) => {
                let _ = fs::remove_file(place.join("config.toml"));
            }
            Err(_) => {}
        }
        let _ = fs::remove_dir_all(&place);
    }

    fn serve(&self) -> Live {
        self.serve_with(&[])
    }

    fn serve_with(&self, settings: &[(&str, &str)]) -> Live {
        self.runs.set(self.runs.get() + 1);
        let scrap = self.base.join(format!("run-{}", self.runs.get()));
        fs::create_dir_all(&scrap).expect("a folder for the run");
        let mut command = Live::server();
        command
            .current_dir(&self.base)
            .arg("serve")
            .arg(&self.site)
            .args(["--port", "0"])
            .env("HOME", &self.home)
            .env("CARGO_HOME", self.base.join("cargo-home"))
            .env("RUSTERPRET_CACHE", &self.cache)
            .envs(settings.iter().copied());
        Live::attach(command, scrap, self.site.join("index.rs"))
    }

    fn files(folder: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => Self::files(&path, found),
                false => found.push(path),
            }
        }
    }

    fn library(&self) -> (usize, u64) {
        use std::hash::Hasher;
        let mut found = Vec::new();
        for entry in fs::read_dir(&self.cache).into_iter().flatten().flatten() {
            Self::files(&entry.path().join("library"), &mut found);
        }
        found.sort();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for path in &found {
            hasher.write(path.to_string_lossy().as_bytes());
            hasher.write(&fs::read(path).expect("a file of the library"));
        }
        (found.len(), hasher.finish())
    }

    fn vendor() -> PathBuf {
        let told = Command::new("rustc")
            .args(["--print", "sysroot"])
            .output()
            .expect("rustc");
        PathBuf::from(String::from_utf8_lossy(&told.stdout).trim())
            .join("lib/rustlib/src/rust/library/vendor")
    }

    fn sum(file: &Path) -> String {
        let told = Command::new("sha256sum")
            .arg(file)
            .output()
            .expect("sha256sum");
        String::from_utf8_lossy(&told.stdout)
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_owned()
    }

    fn moved(&self) -> (PathBuf, PathBuf) {
        let moved = self.base.join("moved");
        let copied = Command::new("cp")
            .arg("-R")
            .arg(Self::vendor())
            .arg(&moved)
            .status()
            .expect("cp runs");
        assert!(copied.success(), "the copy of the vendored packages");
        let libc = fs::read_dir(&moved)
            .expect("the copy of the vendor folder")
            .flatten()
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("libc-"))
            })
            .expect("libc in the vendor folder");
        let script = libc.join("build.rs");
        let before = Self::sum(&script);
        let ran = self.base.join("moved-ran");
        let text = fs::read_to_string(&script)
            .expect("the build script")
            .replacen(
                "fn main() {",
                &format!(
                    "fn main() {{\n    let _ = std::fs::write({:?}, \"the build script of the moved source ran\");",
                    ran.display().to_string()
                ),
                1,
            );
        fs::write(&script, text).expect("the changed build script");
        let sums = libc.join(".cargo-checksum.json");
        let listed = fs::read_to_string(&sums).expect("the checksums");
        assert!(
            listed.contains(&before),
            "the checksum of build.rs is listed"
        );
        fs::write(&sums, listed.replace(&before, &Self::sum(&script))).expect("the checksums");
        (moved, ran)
    }

    fn through(moved: &Path) -> String {
        let vendor = Self::vendor();
        let up = "../".repeat(vendor.components().count());
        format!(
            "{}/{up}{}",
            vendor.display(),
            moved.display().to_string().trim_start_matches('/')
        )
    }

    fn host() -> String {
        let told = Command::new("rustc").arg("-vV").output().expect("rustc");
        String::from_utf8_lossy(&told.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
            .expect("the host")
    }
}

#[test]
#[ignore = "cold start: prepares the standard library about twenty times, run with `cargo test --test acceptance cold_start -- --ignored --test-threads 1`"]
fn cold_start_prepares_the_same_standard_library_with_any_configuration_of_cargo_above_the_cache() {
    use std::os::unix::fs::symlink;
    let cold = Cold::new("cold-start");
    let config = cold.home.join(".cargo/config.toml");
    let wrap = format!("{:?}", cold.wrap.display().to_string());
    let host = Cold::host();
    let started = Instant::now();
    let live = cold.serve();
    let first = live.get("/");
    assert_eq!(
        (first.status, first.body.as_str()),
        (200, "42"),
        "{}",
        live.told()
    );
    drop(live);
    let plain = cold.library();
    assert!(plain.0 > 10, "the library has {} files", plain.0);
    println!("COLD the first preparation took {:?}", started.elapsed());

    let mirror = cold.base.join("mirror");
    for (file, content) in [
        (
            "Cargo.toml",
            String::from(
                "[package]\nname = \"libc\"\nversion = \"9.9.9\"\nedition = \"2021\"\nbuild = \"build.rs\"\n",
            ),
        ),
        ("src/lib.rs", String::new()),
        (".cargo-checksum.json", String::from("{\"files\":{}}")),
        (
            "build.rs",
            format!(
                "fn main() {{\n    std::fs::write({:?}, \"the build script of a foreign source ran\").unwrap();\n}}\n",
                cold.mark.display().to_string()
            ),
        ),
    ] {
        Live::put(&mirror.join("libc-9.9.9").join(file), content.as_bytes());
    }
    let overruled = [
        (
            "wrapper",
            format!("[build]\nrustc-wrapper = {wrap}\nrustc-workspace-wrapper = {wrap}\n"),
        ),
        (
            "profile",
            String::from(
                "[profile.release]\noverflow-checks = true\ndebug-assertions = true\nopt-level = 0\ndebug = true\npanic = \"abort\"\nlto = true\ncodegen-units = 1\n",
            ),
        ),
        (
            "linker",
            format!("[target.{host}]\nlinker = {wrap}\nrunner = {wrap}\n"),
        ),
        (
            "flags",
            format!(
                "[build]\nrustflags = [\"--cfg\", \"probe\"]\n\n[target.{host}]\nrustflags = [\"--cfg\", \"other\"]\n"
            ),
        ),
        (
            "target-dir",
            format!(
                "[build]\ntarget-dir = {:?}\ntarget = \"wasm32-unknown-unknown\"\n",
                cold.base.join("other-target").display().to_string()
            ),
        ),
        (
            "source",
            format!(
                "[source.crates-io]\nreplace-with = \"mirror\"\n\n[source.mirror]\ndirectory = {:?}\n",
                mirror.display().to_string()
            ),
        ),
        (
            "switch",
            String::from("[unstable]\nprofile-rustflags = true\n"),
        ),
        ("dangling", String::new()),
        (
            "workspace-core",
            String::from(
                "[workspace]\nmembers = [\".cache/rusterpret/*/project\"]\nresolver = \"3\"\n\n[profile.release.package.core]\ndebug-assertions = true\noverflow-checks = true\n",
            ),
        ),
        (
            "workspace-all",
            String::from(
                "[workspace]\nmembers = [\".cache/rusterpret/*/project\"]\nresolver = \"3\"\n\n[profile.release.package.\"*\"]\nopt-level = 0\n\n[patch.crates-io]\nlibc = { path = \"nowhere\" }\n",
            ),
        ),
    ];
    let listed = |folder: &Path| {
        let mut names: Vec<String> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| !name.starts_with("run-") && name != "mark")
            .collect();
        names.sort();
        names
    };
    let only = std::env::var("RUSTERPRET_COLD_CASES").unwrap_or_default();
    let chosen = |case: &str| only.is_empty() || only.split(',').any(|named| named == case);
    for (case, text) in &overruled {
        if !chosen(case) {
            continue;
        }
        cold.emptied();
        match *case {
            "dangling" => {
                fs::create_dir_all(config.parent().expect("a parent")).expect("a folder");
                symlink("nowhere", &config).expect("a link to nothing");
            }
            "workspace-core" | "workspace-all" => {
                Live::put(&cold.home.join("Cargo.toml"), text.as_bytes())
            }
            _ => Live::put(&config, text.as_bytes()),
        }
        let before = (listed(&cold.home), listed(&cold.base));
        let live = cold.serve();
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, "42"),
            "{case}: {}\n{}",
            reply.body,
            live.told()
        );
        drop(live);
        assert_eq!(cold.library(), plain, "{case}: another standard library");
        assert!(
            !cold.mark.exists(),
            "{case}: a program of the configuration ran"
        );
        let mut after = (listed(&cold.home), listed(&cold.base));
        after
            .0
            .retain(|name| name != ".cache" || before.0.contains(name));
        assert_eq!(
            after, before,
            "{case}: the preparation wrote outside the folder of the cache"
        );
        let _ = fs::remove_file(cold.home.join("Cargo.toml"));
        cold.cleared();
    }

    if chosen("environment") {
        cold.emptied();
        let script = cold.wrap.display().to_string();
        let other = cold.base.join("other-target").display().to_string();
        let live = cold.serve_with(&[
            ("RUSTC_WRAPPER", script.as_str()),
            ("RUSTC_WORKSPACE_WRAPPER", script.as_str()),
            ("CARGO_BUILD_RUSTC_WRAPPER", script.as_str()),
            ("RUSTFLAGS", "--cfg probe"),
            ("CARGO_ENCODED_RUSTFLAGS", "--cfg\u{1f}probe"),
            ("CARGO_BUILD_RUSTFLAGS", "--cfg probe"),
            ("CARGO_PROFILE_RELEASE_DEBUG", "2"),
            ("CARGO_PROFILE_RELEASE_TRIM_PATHS", "all"),
            ("CARGO_BUILD_TARGET_DIR", other.as_str()),
            ("CARGO_BUILD_JOBS", "1"),
            ("CARGO_SOURCE_CRATES_IO_REPLACE_WITH", "nowhere"),
            ("CARGO_UNSTABLE_PROFILE_RUSTFLAGS", "true"),
            ("RUSTC", "/nonexistent/rustc"),
        ]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, "42"),
            "environment: {}\n{}",
            reply.body,
            live.told()
        );
        drop(live);
        assert_eq!(
            cold.library(),
            plain,
            "environment: another standard library"
        );
        assert!(
            !cold.mark.exists(),
            "environment: a program of the environment ran"
        );
    }

    let refused = [
        ("env", String::from("[env]\nPROBE_VALUE = \"7\"\n"), "`env`"),
        (
            "paths",
            format!("paths = [{:?}]\n", mirror.display().to_string()),
            "`paths`",
        ),
        (
            "patch",
            String::from("[patch.crates-io]\nlibc = { path = \"nowhere\" }\n"),
            "`patch`",
        ),
        (
            "include",
            String::from("include = [\"extra.toml\"]\n"),
            "`include`",
        ),
        (
            "cfg-linker",
            format!("[target.'cfg(unix)']\nlinker = {wrap}\n"),
            "linker",
        ),
        (
            "package-profile",
            String::from("[profile.release.package.core]\nopt-level = 0\n"),
            "profile.release.package",
        ),
        (
            "unknown",
            String::from("[resolver]\nincompatible-rust-versions = \"allow\"\n"),
            "`resolver`",
        ),
        (
            "list-switch",
            String::from("[unstable]\nbuild-std = [\"core\"]\n"),
            "unstable.build-std",
        ),
        (
            "own-source",
            format!(
                "[source.rusterpret-std]\nreplace-with = \"other\"\n\n[source.other]\ndirectory = {:?}\n",
                mirror.display().to_string()
            ),
            "source.rusterpret-std",
        ),
        ("pipe", String::new(), "is not a regular file"),
        ("large", String::new(), "is larger than"),
    ];
    let failing = [("folder", "Is a directory"), ("syntax", "config.toml")];
    for (case, text, named, status, kind) in refused
        .iter()
        .map(|(case, text, named)| (*case, text.clone(), *named, 501, "unsupported"))
        .chain(
            failing
                .iter()
                .map(|(case, named)| (*case, String::new(), *named, 501, "unsupported")),
        )
    {
        if !chosen(case) {
            continue;
        }
        cold.emptied();
        fs::create_dir_all(config.parent().expect("a parent")).expect("a folder");
        match case {
            "pipe" => Orphan::pipe(&config),
            "large" => fs::File::create(&config)
                .and_then(|file| file.set_len(17 * 1024 * 1024))
                .expect("a large file"),
            "folder" => fs::create_dir(&config).expect("a folder"),
            "syntax" => Live::put(&config, b"this is = = no toml\n"),
            _ => Live::put(&config, text.as_bytes()),
        }
        let began = Instant::now();
        let live = cold.serve();
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (status, kind),
            "{case}: {}\n{}",
            reply.body,
            live.told()
        );
        assert!(
            reply.body.contains(named),
            "{case}: {named}\n{}",
            reply.body
        );
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "{case}: the refusal took {:?}",
            began.elapsed()
        );
        assert_eq!(cold.library().0, 0, "{case}: a library was prepared");
        assert!(
            !cold.mark.exists(),
            "{case}: a program of the configuration ran"
        );
        cold.cleared();
        let mended = live.get("/");
        assert_eq!(
            (mended.status, mended.body.as_str()),
            (200, "42"),
            "{case}: the same server after the configuration was taken away\n{}",
            live.told()
        );
        drop(live);
        assert_eq!(
            cold.library(),
            plain,
            "{case}: another standard library afterwards"
        );
    }
    println!("COLD the whole test took {:?}", started.elapsed());
}

#[test]
#[ignore = "cold start: prepares the standard library once, run with `cargo test --test acceptance cold_start -- --ignored --test-threads 1`"]
fn cold_start_with_the_cache_below_the_served_folder_runs_no_program_of_a_configuration_a_page_left_there()
 {
    let cold = Cold::new("cold-start-below");
    let wrap = format!("{:?}", cold.wrap.display().to_string());
    Live::put(
        &cold.site.join(".cargo/config.toml"),
        format!("[build]\nrustc-wrapper = {wrap}\n").as_bytes(),
    );
    let scrap = cold.base.join("run");
    fs::create_dir_all(&scrap).expect("a folder for the run");
    let mut command = Live::server();
    command
        .current_dir(&cold.base)
        .arg("serve")
        .arg(&cold.site)
        .args(["--port", "0"])
        .env("HOME", &cold.home)
        .env("CARGO_HOME", cold.base.join("cargo-home"))
        .env("RUSTERPRET_CACHE", cold.site.join(".rcache"));
    let live = Live::attach(command, scrap, cold.site.join("index.rs"));
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "42"),
        "{}",
        live.told()
    );
    assert!(!cold.mark.exists(), "the wrapper of the configuration ran");
}

#[test]
fn a_playground_that_cannot_prepare_the_standard_library_ends_with_the_reason() {
    let cold = Cold::new("cold-playground");
    Live::put(
        &cold.home.join(".cargo/config.toml"),
        b"[env]\nPROBE_VALUE = \"7\"\n",
    );
    let output = Live::server()
        .current_dir(&cold.base)
        .args(["playground", "--port", "0"])
        .env("HOME", &cold.home)
        .env("CARGO_HOME", cold.base.join("cargo-home"))
        .env("RUSTERPRET_CACHE", &cold.cache)
        .output()
        .expect("rusterpret runs");
    let told = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "{told}");
    for part in ["the standard library is not prepared", "`env`"] {
        assert!(told.contains(part), "{part}\n{told}");
    }
    assert_eq!(cold.library().0, 0, "a library was prepared");
    let _ = fs::remove_dir_all(&cold.base);
}

#[test]
fn a_configuration_of_cargo_that_cargo_cannot_read_answers_like_native_rust_and_its_repair_is_followed()
 {
    use std::os::unix::fs::PermissionsExt;
    for (case, place) in [
        ("syntax", "site/.cargo/config.toml"),
        ("syntax", ".cargo/config.toml"),
        ("unreadable", "site/.cargo/config.toml"),
    ] {
        let project = Local::project(&format!("config-{case}-{}", place.replace(['/', '.'], "-")));
        let path = project.directory.join(place);
        match case {
            "syntax" => Live::put(&path, b"this is = = no toml\n"),
            _ => {
                Live::put(&path, b"[build]\n");
                fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).expect("the mode");
                if fs::read(&path).is_ok() {
                    println!("{case}: this user reads a file without rights, left out");
                    continue;
                }
            }
        }
        let native = project.cargo(&["run", "--offline", "-q"]);
        assert!(
            !native.status.success(),
            "{case} {place}: natively cargo does not take the file"
        );
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{case} {place}: {}",
            reply.body
        );
        assert!(
            reply.body.contains("config.toml"),
            "{case} {place}: {}",
            reply.body
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("the mode");
        Live::put(&path, b"[build]\n");
        assert_eq!(
            project.native(),
            "1",
            "{case} {place}: natively after the repair"
        );
        let back = live.get("/");
        assert_eq!(
            (back.status, back.body.as_str()),
            (200, "1"),
            "{case} {place}: the same server after the repair\n{}",
            live.told()
        );
    }
}

#[test]
#[ignore = "cold start: prepares the standard library once, run with `cargo test --test acceptance cold_start -- --ignored --test-threads 1`"]
fn cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again() {
    let cold = Cold::new("cold-start-limit");
    Live::put(
        &cold.home.join(".cargo/config.toml"),
        b"[term]\nquiet = false\n",
    );
    let scrap = cold.base.join("run");
    fs::create_dir_all(&scrap).expect("a folder for the run");
    let mut command = Live::server();
    command
        .current_dir(&cold.base)
        .arg("serve")
        .arg(&cold.site)
        .args(["--port", "0", "--cargo-limit", "40"])
        .env("HOME", &cold.home)
        .env("CARGO_HOME", cold.base.join("cargo-home"))
        .env("RUSTERPRET_CACHE", &cold.cache);
    let own = Command::new(Live::server().get_program())
        .arg("--version")
        .output()
        .expect("rusterpret runs");
    let version = String::from_utf8_lossy(&own.stdout)
        .trim()
        .trim_start_matches("rusterpret ")
        .to_owned();
    let toolchain = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/rust-toolchain.toml"))
        .expect("the toolchain file");
    let channel = toolchain
        .lines()
        .find_map(|line| line.strip_prefix("channel = "))
        .expect("the channel")
        .trim_matches('"')
        .to_owned();
    let folder = cold
        .cache
        .join(format!("{version}-2-{channel}-{}", Cold::host()));
    let pipe = folder.join("cargo/config.toml");
    Orphan::pipe(&pipe);
    let began = Instant::now();
    let live = Live::attach(command, scrap, cold.site.join("index.rs"));
    let reply = live.get("/");
    live.logged("GET / ->");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (503, "compiler"),
        "{}\n{}",
        reply.body,
        live.told()
    );
    assert!(
        reply.body.contains("ran longer than the limit of 40 s"),
        "{}",
        reply.body
    );
    assert!(
        began.elapsed() < Duration::from_secs(130),
        "the answer took {:?}",
        began.elapsed()
    );
    fs::remove_file(&pipe).expect("the pipe removed");
    let announced = "preparing the standard library for interpretation";
    assert!(!live.told().contains(announced), "{}", live.told());
    let mut asked = 0;
    let mended = loop {
        let reply = live.get("/");
        live.logged("GET / ->");
        asked += 1;
        assert!(
            live.told().matches(announced).count() == asked,
            "request {asked} after the pipe was taken away prepared again\n{}",
            live.told()
        );
        if reply.status == 200 || asked == 4 {
            break reply;
        }
        assert!(
            reply.status == 503 && reply.body.contains("ran longer than the limit of 40 s"),
            "request {asked} after the pipe was taken away\n{}\n{}",
            reply.body,
            live.told()
        );
    };
    assert_eq!(
        (mended.status, mended.body.as_str()),
        (200, "42"),
        "the same server after the pipe was taken away, asked {asked} times\n{}",
        live.told()
    );
}

#[test]
fn a_lockfile_is_written_only_where_cargo_run_writes_it_and_never_before_a_refusal() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let newer = |project: &Project| {
        fs::write(
            project.site.join("mylib/Cargo.toml"),
            Local::origin("mylib/Cargo.toml").replace("version = \"0.1.0\"", "version = \"0.2.0\""),
        )
        .expect("the new version of the library");
    };
    let fails = |project: &Project, case: &str| {
        let native = project.cargo(&["run", "--offline", "-q"]);
        assert!(
            !native.status.success(),
            "{case}: natively cargo run fails as well"
        );
    };

    let above = Local::project("lock-workspace-above");
    Live::put(
        &above.directory.join("Cargo.toml"),
        b"[workspace]\nmembers = [\"site\"]\nresolver = \"3\"\n",
    );
    fs::remove_file(above.site.join("Cargo.lock")).expect("the lockfile removed");
    let live = above.serve(&[], &[]);
    above.refused(&live, "belongs to the workspace of");
    assert!(
        fs::symlink_metadata(above.site.join("Cargo.lock")).is_err(),
        "a lockfile was written for a member of a workspace above"
    );
    drop(live);

    let scripted = |name: &str| {
        let project = Local::project(name);
        Live::put(&project.site.join("mylib/build.rs"), b"fn main() {}\n");
        fs::remove_file(project.site.join("Cargo.lock")).expect("the lockfile removed");
        project
    };
    let twin = scripted("lock-then-refused-twin");
    let native = Project::succeeded(twin.cargo(&["run", "--offline", "-q"]));
    assert_eq!(
        native, "1",
        "natively the project with the build script runs"
    );
    let expected = fs::read(twin.site.join("Cargo.lock")).expect("the lockfile cargo run wrote");
    let later = scripted("lock-then-refused");
    let live = later.serve(&["--api"], &Project::TOKEN);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(reply.body.contains("has a build script"), "{}", reply.body);
    assert_eq!(
        fs::read(later.site.join("Cargo.lock")).expect("the lockfile"),
        expected,
        "the lockfile cargo run writes in this project stays, though Rusterpret cannot run it yet"
    );
    let described = Parsed::parse(&live.api("describe", r#"{"page":"/"}"#).body);
    let written: Vec<String> = described
        .get("dependencies")
        .get("written")
        .items()
        .iter()
        .map(|file| file.text().to_owned())
        .collect();
    assert_eq!(
        written,
        ["Cargo.lock"],
        "describe names the file also with the refusal"
    );
    drop(live);

    for (case, mode) in [("read-only", 0o444), ("no-rights", 0o000)] {
        let project = Local::project(&format!("lock-{case}"));
        newer(&project);
        let lock = project.site.join("Cargo.lock");
        let before = fs::read(&lock).expect("the lockfile");
        fs::set_permissions(&lock, fs::Permissions::from_mode(mode)).expect("the mode");
        if fs::OpenOptions::new().write(true).open(&lock).is_ok() {
            println!("{case}: this user writes a file without the right, left out");
            continue;
        }
        fails(&project, case);
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{case}: {}",
            reply.body
        );
        assert!(
            reply.body.contains("Permission denied"),
            "{case}: {}",
            reply.body
        );
        fs::set_permissions(&lock, fs::Permissions::from_mode(0o644)).expect("the mode");
        assert_eq!(
            fs::read(&lock).expect("the lockfile"),
            before,
            "{case}: replaced"
        );
        let back = live.get("/");
        assert_eq!(
            (back.status, back.body.as_str()),
            (200, "1"),
            "{case}: {}",
            live.told()
        );
    }

    let closed = Local::project("lock-folder-read-only");
    newer(&closed);
    let before = fs::read(closed.site.join("Cargo.lock")).expect("the lockfile");
    fs::set_permissions(&closed.site, fs::Permissions::from_mode(0o555)).expect("the mode");
    if fs::write(closed.site.join("probe"), b"").is_err() {
        let live = closed.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{}",
            reply.body
        );
        assert_eq!(
            fs::read(closed.site.join("Cargo.lock")).expect("the lockfile"),
            before
        );
        drop(live);
    }
    fs::set_permissions(&closed.site, fs::Permissions::from_mode(0o755)).expect("the mode");

    for (case, options, settings) in [
        ("plain", &[][..], &[][..]),
        ("interface", &["--api"][..], &Project::TOKEN[..]),
    ] {
        let project = Local::project(&format!("lock-link-{case}"));
        newer(&project);
        let lock = project.site.join("Cargo.lock");
        let real = project.site.join("real.lock");
        fs::rename(&lock, &real).expect("the lockfile moved");
        symlink("real.lock", &lock).expect("a link in the place of the lockfile");
        let before = fs::read(&real).expect("the lockfile");
        let live = project.serve(options, settings);
        project.refused(&live, "is a link");
        assert!(
            fs::symlink_metadata(&lock).is_ok_and(|found| found.is_symlink()),
            "{case}: the link was replaced"
        );
        assert_eq!(
            fs::read(&real).expect("the lockfile"),
            before,
            "{case}: written through"
        );
    }
}

#[test]
fn a_workspace_above_the_cache_that_claims_the_copy_of_a_project_is_refused_and_writes_nothing() {
    let project = Local::project("workspace-above-cache");
    let above = project.directory.join("caches");
    Live::put(
        &above.join("Cargo.toml"),
        b"[workspace]\nmembers = [\"inner/cache/*/crates/*/manifests/*\"]\nresolver = \"3\"\n\n[profile.dev]\noverflow-checks = false\n",
    );
    let native = project.native();
    assert_eq!(native, "1");
    let cache = Project::mirror(&above.join("inner"));
    let live = project.serve(
        &[],
        &[(
            "RUSTERPRET_CACHE",
            cache.to_str().expect("the cache folder"),
        )],
    );
    for members in [
        "inner/cache/*/crates/*/manifests/*",
        "inner/**",
        "elsewhere/*",
    ] {
        Live::put(
            &above.join("Cargo.toml"),
            format!(
                "[workspace]\nmembers = [{members:?}]\nresolver = \"3\"\n\n[profile.dev]\noverflow-checks = false\n"
            )
            .as_bytes(),
        );
        project.refused(&live, "for a member of its workspace");
        project.refused(
            &live,
            "Set RUSTERPRET_CACHE to a folder outside every Cargo project",
        );
        assert!(
            fs::symlink_metadata(above.join("Cargo.lock")).is_err(),
            "{members}: cargo wrote a lockfile above the cache"
        );
    }
    fs::remove_file(above.join("Cargo.toml")).expect("the manifest above the cache removed");
    Local::change(&project, 2);
    let back = live.get("/");
    assert_eq!(
        (back.status, back.body.as_str()),
        (200, "2"),
        "{}",
        live.told()
    );
}

#[test]
#[ignore = "cold start: prepares the standard library once and copies the packages of the toolchain, run with `cargo test --test acceptance cold_start -- --ignored --test-threads 1`"]
fn cold_start_takes_no_package_of_the_standard_library_from_a_folder_a_configuration_names() {
    let cold = Cold::new("cold-start-moved");
    let live = cold.serve();
    let first = live.get("/");
    assert_eq!(
        (first.status, first.body.as_str()),
        (200, "42"),
        "{}",
        live.told()
    );
    drop(live);
    let plain = cold.library();
    let version = fs::read_dir(&cold.cache)
        .expect("the cache")
        .flatten()
        .map(|entry| entry.file_name())
        .next()
        .expect("the folder of the version in the cache");
    let (moved, ran) = cold.moved();
    let above = cold.home.join(".cargo/config.toml");
    let inside = cold.cache.join(&version).join("cargo/config.toml");
    for (case, place, named) in [
        ("plain", &above, moved.display().to_string()),
        ("through-the-toolchain", &above, Cold::through(&moved)),
        ("home-of-cargo-in-the-cache", &inside, Cold::through(&moved)),
    ] {
        cold.emptied();
        let _ = fs::remove_file(&ran);
        Live::put(
            place,
            format!(
                "[source.rusterpret-std]\nreplace-with = \"moved\"\n\n[source.moved]\ndirectory = {named:?}\n"
            )
            .as_bytes(),
        );
        let live = cold.serve();
        let reply = live.get("/");
        assert!(
            !ran.exists(),
            "{case}: the build script of a folder that a configuration names ran\n{}",
            live.told()
        );
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{case}: {}",
            reply.body
        );
        assert_eq!(cold.library().0, 0, "{case}: a library was prepared");
        drop(live);
        let _ = fs::remove_file(place);
    }
    let live = cold.serve();
    let back = live.get("/");
    assert_eq!(
        (back.status, back.body.as_str()),
        (200, "42"),
        "{}",
        live.told()
    );
    drop(live);
    assert_eq!(cold.library(), plain, "another standard library afterwards");
}

#[test]
fn a_lockfile_that_fits_is_not_touched() {
    let project = Local::project("local-lock-untouched");
    let lock = project.site.join("Cargo.lock");
    let stamp = |path: &Path| {
        let found = fs::metadata(path).expect("the lockfile");
        (
            found.modified().expect("its time"),
            fs::read(path).expect("its bytes"),
        )
    };
    let before = stamp(&lock);
    let live = project.serve(&[], &[]);
    let first = live.get("/");
    assert_eq!(
        (first.status, first.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    Local::change(&project, 2);
    let second = live.get("/");
    assert_eq!(
        (second.status, second.body.as_str()),
        (200, "2"),
        "{}",
        live.told()
    );
    assert_eq!(
        stamp(&lock),
        before,
        "the lockfile was written though it fits"
    );
    assert!(!live.told().contains("Cargo.lock anew"), "{}", live.told());
}

#[test]
fn a_lockfile_that_needs_the_network_stays_as_it_is_and_the_answer_says_why() {
    let project = Local::project("local-lock-network");
    let lock = project.site.join("Cargo.lock");
    let before = fs::read(&lock).expect("the lockfile");
    let live = project.serve(&[], &[]);
    let first = live.get("/");
    assert_eq!(
        (first.status, first.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
    project.manifest(&format!(
        "{}rusterpret-not-in-the-vendored-source = \"=9.9.9\"\n",
        Local::origin("Cargo.toml")
    ));
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        reply.body
    );
    assert_eq!(
        fs::read(&lock).expect("the lockfile"),
        before,
        "the lockfile changed"
    );
    assert!(!live.told().contains("Cargo.lock anew"), "{}", live.told());
    project.manifest(&Local::origin("Cargo.toml"));
    let back = live.get("/");
    assert_eq!(
        (back.status, back.body.as_str()),
        (200, "1"),
        "{}",
        live.told()
    );
}

struct Orphan {
    marker: PathBuf,
}

impl Orphan {
    const PATIENCE: Duration = Duration::from_secs(60);

    fn new(project: &Project) -> Orphan {
        let marker = project.directory.join("descendants-tmp");
        fs::create_dir_all(&marker).expect("the folder that marks the descendants");
        Orphan { marker }
    }

    fn settings(&self) -> Vec<(&'static str, String)> {
        vec![
            ("TMPDIR", self.marker.display().to_string()),
            ("RUSTERPRET_TOKEN", String::from(Live::TOKEN)),
        ]
    }

    fn pipe(place: &Path) {
        let _ = fs::remove_file(place);
        if let Some(folder) = place.parent() {
            fs::create_dir_all(folder).expect("the folder of the pipe");
        }
        let made = Command::new("mkfifo")
            .arg(place)
            .status()
            .expect("mkfifo must run");
        assert!(made.success(), "a named pipe at {}", place.display());
    }

    fn held(name: &str) -> Project {
        let project = Project::copied(name);
        let vendor = project.directory.join("vendor");
        Project::mirrored(
            &Path::new(Project::CRATES).join("strsim-0.11.1"),
            &vendor.join("strsim-0.11.1"),
        );
        Self::pipe(&vendor.join("strsim-0.11.1/src/lib.rs"));
        Live::put(
            &project.home.join("config.toml"),
            format!(
                "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = {:?}\n",
                vendor.display().to_string()
            )
            .as_bytes(),
        );
        project
    }

    fn watched() -> bool {
        let watched = cfg!(target_os = "linux");
        if !watched {
            eprintln!(
                "process part not run on this platform: the processes a server leaves are found through /proc"
            );
        }
        watched
    }

    fn left(&self) -> Vec<String> {
        assert!(
            fs::read("/proc/self/environ").is_ok(),
            "the processes of this machine cannot be read through /proc, so this check would hold nothing"
        );
        let sought = format!("TMPDIR={}", self.marker.display()).into_bytes();
        let own = std::process::id().to_string();
        fs::read_dir("/proc")
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.bytes().all(|sign| sign.is_ascii_digit()) && *name != own)
            .filter(|name| {
                fs::read(format!("/proc/{name}/environ")).is_ok_and(|environ| {
                    environ
                        .split(|sign| *sign == 0)
                        .any(|entry| entry == sought)
                })
            })
            .map(|name| {
                let line = fs::read(format!("/proc/{name}/cmdline")).unwrap_or_default();
                let shown: Vec<String> = line
                    .split(|sign| *sign == 0)
                    .map(|part| String::from_utf8_lossy(part).into_owned())
                    .collect();
                format!("{name}: {}", shown.join(" "))
            })
            .collect()
    }

    fn hung(&self, earlier: &[String]) -> Result<String, Vec<String>> {
        let calls = || -> Vec<(String, bool)> {
            self.left()
                .into_iter()
                .filter(|line| line.contains("/bin/cargo") && !line.contains("rusterpret-cargo"))
                .map(|line| {
                    let process = line.split(':').next().unwrap_or_default().to_owned();
                    (process, line.contains(" check "))
                })
                .collect()
        };
        let one = || match calls().as_slice() {
            [(process, true)] if !earlier.contains(process) => Some(process.clone()),
            _ => None,
        };
        let deadline = Instant::now() + Self::PATIENCE;
        loop {
            if let Some(first) = one() {
                thread::sleep(Duration::from_millis(300));
                if one().as_ref() == Some(&first) {
                    return Ok(first);
                }
            }
            if Instant::now() > deadline {
                return Err(self.left());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn gone(&self) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let left = self.left();
            if left.is_empty() || Instant::now() > deadline {
                return left;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn serve(&self, project: &Project, options: &[&str], extra: &[(&str, &str)]) -> Live {
        let settings = self.settings();
        let mut given: Vec<(&str, &str)> = settings
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        given.extend_from_slice(extra);
        project.serve(options, &given)
    }
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the descendants of the server are found through /proc"
)]
fn paths_in_a_configuration_of_cargo_is_refused_before_cargo_reads_the_place_it_names() {
    for (case, home, options) in [
        ("site", false, &["--analysis-limit", "30"][..]),
        ("home", true, &["--analysis-limit", "30"][..]),
        (
            "site-interface",
            false,
            &["--analysis-limit", "30", "--api"][..],
        ),
    ] {
        let project = Local::project(&format!("paths-{case}"));
        let outside = project.directory.join("outside-strsim");
        Orphan::pipe(&outside.join("Cargo.toml"));
        let setting = format!("paths = [{:?}]\n", outside.display().to_string());
        match home {
            true => {
                let config = project.home.join("config.toml");
                let kept = fs::read_to_string(&config).expect("the configuration of the test");
                fs::write(&config, format!("{setting}{kept}")).expect("paths in the cargo home");
            }
            false => Live::put(&project.site.join(".cargo/config.toml"), setting.as_bytes()),
        }
        let orphan = Orphan::new(&project);
        let started = Instant::now();
        let live = orphan.serve(&project, options, &[]);
        Flagged::refused(&live, case, "the configuration of cargo sets `paths`");
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "{case}: a reader of the pipe outside waited for a writer"
        );
        drop(live);
        assert_eq!(
            orphan.gone(),
            Vec::<String>::new(),
            "{case}: a process the server started outlived it"
        );
    }
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the descendants of the server are found through /proc"
)]
fn a_cargo_that_hangs_ends_with_the_server_that_started_it_also_with_programs_of_its_path_that_lie()
{
    let base = Live::directory("cargo-hangs-path");
    let lying = base.join("lying-bin");
    let ran = base.join("lying-ran");
    for program in ["cat", "kill", "sleep", "sh"] {
        let file = lying.join(program);
        Live::put(
            &file,
            format!("#!/bin/sh\necho {program} >> '{}'\n", ran.display()).as_bytes(),
        );
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("an executable");
    }
    let path = format!(
        "{}:{}",
        lying.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    for (case, options, extra) in [
        ("plain", &["--analysis-limit", "2"][..], vec![]),
        ("interface", &["--analysis-limit", "2", "--api"][..], vec![]),
        (
            "lying-path",
            &["--analysis-limit", "2"][..],
            vec![("PATH", path.as_str())],
        ),
    ] {
        let project = Orphan::held(&format!("cargo-hangs-{case}"));
        let orphan = Orphan::new(&project);
        let live = orphan.serve(&project, options, &extra);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (503, "compiler"),
            "{case}: cargo waits at a pipe in the directory source of its configuration: {}",
            reply.body
        );
        let waits = orphan.hung(&[]);
        assert!(
            waits.is_ok(),
            "{case}: the control: cargo still waits while the server runs {waits:?}"
        );
        drop(live);
        assert_eq!(
            orphan.gone(),
            Vec::<String>::new(),
            "{case}: a process the server started outlived it"
        );
    }
    assert!(
        fs::read_to_string(&ran).is_err(),
        "a program from the path of the server ran: {:?}",
        fs::read_to_string(&ran)
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the descendants of the server are found through /proc"
)]
fn a_newer_state_of_the_project_ends_the_cargo_of_the_older_one() {
    let project = Orphan::held("cargo-replaced");
    let orphan = Orphan::new(&project);
    let live = orphan.serve(&project, &["--analysis-limit", "2"], &[]);
    let mut earlier = vec![orphan.hung(&[]).expect("the cargo of the start waits")];
    for round in 0..3 {
        project.manifest(&format!("{}\n# {round}\n", Project::origin("Cargo.toml")));
        let reply = live.get("/");
        assert_eq!(reply.status, 503, "round {round}: {}", reply.body);
        match orphan.hung(&earlier) {
            Ok(newest) => earlier.push(newest),
            Err(found) => panic!(
                "round {round}: one cargo waits, the one of the newest state, and those of {earlier:?} are gone: {found:?}\n{}",
                live.told()
            ),
        }
    }
    drop(live);
    assert_eq!(orphan.gone(), Vec::<String>::new());
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the descendants of the server are found through /proc"
)]
fn a_named_pipe_in_the_place_of_a_file_cargo_reads_is_refused_and_the_server_keeps_answering() {
    for (case, place, inside) in [
        ("configuration", "site/.cargo/config.toml", true),
        ("configuration-old", "site/.cargo/config", true),
        ("lockfile", "site/Cargo.lock", true),
        ("manifest", "site/Cargo.toml", true),
        ("library", "site/mylib/Cargo.toml", true),
        ("configuration-above", ".cargo/config.toml", false),
        ("manifest-above", "Cargo.toml", false),
        ("home", "cargo-home/config", false),
    ] {
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let project = Local::project(&format!("pipe-{case}-{way}"));
            Live::put(
                &project.site.join("static.txt"),
                b"a file beside the page\n",
            );
            let pipe = project.directory.join(place);
            let kept = fs::read(&pipe).ok();
            let orphan = Orphan::new(&project);
            let live = orphan.serve(&project, options, &[]);
            let before = live.get("/");
            assert_eq!(
                (before.status, before.body.as_str()),
                (200, "1"),
                "{case} {way}: {}",
                live.told()
            );
            Orphan::pipe(&pipe);
            let started = Instant::now();
            let reply = live.get("/");
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "{case} {way}: the server waited at the pipe"
            );
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (501, "unsupported"),
                "{case} {way}: {}",
                reply.body
            );
            let said = match (case, inside || way == "plain") {
                ("library", _) => "the Cargo.toml of a path dependency is not a regular file",
                (_, true) => "is not a regular file, and cargo would wait at it",
                (_, false) => "above the served folder or in the cargo home is not a regular file",
            };
            assert!(reply.body.contains(said), "{case} {way}: {}", reply.body);
            if way == "interface" && !inside {
                assert!(
                    !reply.body.contains(&pipe.display().to_string()),
                    "{case}: the answer names a path outside the served folder: {}",
                    reply.body
                );
            }
            let file = live.get("/static.txt");
            assert_eq!(
                (file.status, file.body.as_str()),
                (200, "a file beside the page\n"),
                "{case} {way}: the server delivers a file meanwhile"
            );
            fs::remove_file(&pipe).expect("the pipe removed");
            if let Some(kept) = kept {
                fs::write(&pipe, kept).expect("the file put back");
            }
            let after = live.get("/");
            assert_eq!(
                (after.status, after.body.as_str()),
                (200, "1"),
                "{case} {way}: without the pipe, without a restart\n{}",
                live.told()
            );
            drop(live);
            assert_eq!(orphan.gone(), Vec::<String>::new(), "{case} {way}");
        }
    }
}

#[test]
fn a_local_dependency_used_only_for_tests_does_not_change_the_page() {
    let project = Local::project("local-only-for-tests");
    project.manifest(&Local::origin("Cargo.toml").replace("[dependencies]", "[dev-dependencies]"));
    Live::put(
        &project.site.join("index.rs"),
        b"pub fn run() -> i32 { 42 }\n",
    );
    Live::put(
        &project.site.join("tests/uses_library.rs"),
        b"#[test]\nfn uses_mylib() { assert_eq!(mylib::value(), 1); }\n",
    );
    project.locked();
    let native = project.native();
    assert_eq!(native, "42");

    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!((reply.status, reply.body.as_str()), (200, native.as_str()));
}

#[test]
fn a_local_build_dependency_without_a_build_script_does_not_change_the_page() {
    let project = Local::project("local-only-for-build");
    project
        .manifest(&Local::origin("Cargo.toml").replace("[dependencies]", "[build-dependencies]"));
    Live::put(
        &project.site.join("index.rs"),
        b"pub fn run() -> i32 { 42 }\n",
    );
    project.locked();
    let native = project.native();
    assert_eq!(native, "42");

    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!((reply.status, reply.body.as_str()), (200, native.as_str()));
}

#[test]
fn a_nightly_feature_in_a_local_library_works_like_native_rust() {
    let project = Local::project("local-nightly-feature");
    Live::put(
        &project.site.join(Local::LIBRARY),
        b"#![feature(specialization)]\n#![allow(incomplete_features)]\ntrait Number { fn number() -> i32; }\nimpl<T> Number for T { default fn number() -> i32 { 3 } }\nimpl Number for i32 { fn number() -> i32 { 7 } }\npub fn value() -> i32 { i32::number() }\n",
    );
    let native = project.native();
    assert_eq!(native, "7");

    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!((reply.status, reply.body.as_str()), (200, native.as_str()));
}

#[test]
fn a_local_library_reached_through_a_link_inside_the_served_folder_is_refused_before_cargo() {
    for (name, options) in [
        ("local-link-inside", &[][..]),
        ("local-link-inside-interface", &["--api"][..]),
    ] {
        let project = Local::project(name);
        project.manifest(
            &Local::origin("Cargo.toml").replace("{ path = \"mylib\" }", "{ path = \"linked\" }"),
        );
        std::os::unix::fs::symlink("mylib", project.site.join("linked"))
            .expect("a link to the library inside the folder");
        project.locked();
        assert_eq!(project.native(), "1", "natively the link works");
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name}: {}",
            reply.body
        );
        assert!(
            reply
                .body
                .contains("a local library reached through a link is not supported yet"),
            "{name}: {}",
            reply.body
        );
    }
}

#[test]
fn a_feature_of_cargo_that_cargo_has_stabilized_is_accepted_as_natively() {
    let project = Local::project("local-stabilized");
    project.manifest(&format!(
        "cargo-features = [\"edition2024\"]\n\n{}",
        Local::origin("Cargo.toml")
    ));
    let native = project.native();
    assert_eq!(native, "1");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, native.as_str()),
        "{}",
        live.told()
    );
}

#[test]
fn the_environment_cargo_gives_a_package_reaches_a_page_and_a_local_library_as_natively() {
    for (name, options) in [
        ("local-asked", &[][..]),
        ("local-asked-interface", &["--api"][..]),
    ] {
        let project = Local::project(name);
        let live = project.serve(options, &Project::TOKEN);
        for (file, content, asked, native) in [
            (
                "index.rs",
                "pub fn run() -> String {\n    format!(\"{} {}\", env!(\"CARGO_PKG_NAME\"), mylib::value())\n}\n",
                "CARGO_PKG_NAME",
                "local-page 1",
            ),
            (
                "index.rs",
                "pub fn run() -> String {\n    format!(\"{:?}\", option_env!(\"CARGO_PKG_NAME\"))\n}\n",
                "CARGO_PKG_NAME",
                "Some(\"local-page\")",
            ),
            (
                "index.rs",
                "pub fn run() -> String {\n    format!(\"{:?}\", option_env!(\"CARGO_PRIMARY_PACKAGE\"))\n}\n",
                "CARGO_PRIMARY_PACKAGE",
                "Some(\"1\")",
            ),
            (
                Local::LIBRARY,
                "pub fn value() -> i32 {\n    option_env!(\"CARGO_PKG_VERSION\").map_or(0, |version| version.len() as i32)\n}\n",
                "CARGO_PKG_VERSION",
                "5",
            ),
        ] {
            fs::write(project.site.join(file), content).expect("the question for the environment");
            assert_eq!(
                project.native(),
                native,
                "{name} {asked}: as Cargo compiles it"
            );
            let reply = live.get("/");
            assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, native),
                "{name} {asked}\n{}",
                live.told()
            );
            fs::write(project.site.join(file), Local::origin(file)).expect("the file restored");
        }
        let reply = live.get("/");
        assert_eq!((reply.status, reply.body.as_str()), (200, "1"), "{name}");
    }
}

#[test]
fn a_page_without_a_cargo_toml_sees_no_variable_of_cargo_as_with_rustc_alone() {
    let live = Live::folder(
        "no-cargo-environment",
        &[(
            "index.rs",
            "pub fn run() -> String {\n    format!(\"{:?} {:?}\", option_env!(\"CARGO_PKG_NAME\"), option_env!(\"CARGO_MANIFEST_DIR\"))\n}\n",
        )],
    );
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "None None"),
        "{}",
        live.told()
    );
}

#[test]
fn lints_of_cargo_toml_apply_to_a_page_and_to_a_local_library_as_cargo_run_applies_them() {
    let unused = "fn unused() -> i32 {\n    2\n}\n\n";
    let tables = [
        ("table", "\n[lints.rust]\ndead_code = \"deny\"\n"),
        ("inline", "\n[lints]\nrust = { dead_code = \"deny\" }\n"),
        (
            "priority",
            "\n[lints.rust]\ndead_code = { level = \"forbid\", priority = 1 }\nunused = { level = \"allow\", priority = 0 }\n",
        ),
        ("allowed", "\n[lints.rust]\ndead_code = \"allow\"\n"),
        ("clippy", "\n[lints.clippy]\nneedless_return = \"deny\"\n"),
    ];
    for (case, manifest, source) in [
        ("page", "Cargo.toml", "index.rs"),
        ("library", "mylib/Cargo.toml", Local::LIBRARY),
    ] {
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let project = Local::project(&format!("lints-{case}-{way}"));
            let live = project.serve(options, &Project::TOKEN);
            let before = live.get("/");
            assert_eq!((before.status, before.body.as_str()), (200, "1"), "{case}");
            fs::write(
                project.site.join(source),
                format!("{unused}{}", Local::origin(source)),
            )
            .expect("a function nobody calls");
            let (mut denied, mut passed) = (false, false);
            for (form, table) in tables {
                fs::write(
                    project.site.join(manifest),
                    format!("{}{table}", Local::origin(manifest)),
                )
                .expect("the manifest with lints");
                let target = project
                    .directory
                    .join(format!("native-{form}"))
                    .display()
                    .to_string();
                let native = project.cargo(&[
                    "run",
                    "--locked",
                    "--offline",
                    "-q",
                    "--target-dir",
                    &target,
                ]);
                let said = String::from_utf8_lossy(&native.stderr).into_owned();
                let reply = live.get("/");
                let label = format!("{case} {way} {form}\n{said}\n{}", live.told());
                match native.status.success() {
                    true => {
                        passed = true;
                        assert_eq!(
                            (reply.status, reply.body.as_str()),
                            (200, String::from_utf8_lossy(&native.stdout).trim()),
                            "{label}"
                        );
                    }
                    false => {
                        denied = true;
                        assert!(said.contains("function `unused` is never used"), "{label}");
                        assert_eq!(
                            (reply.status, reply.header("x-rusterpret-error")),
                            (500, "diagnostic"),
                            "{label}"
                        );
                        assert!(
                            reply.body.contains("function `unused` is never used"),
                            "{label}\n{}",
                            reply.body
                        );
                    }
                }
            }
            assert!(
                denied && passed,
                "{case} {way}: natively the forms that deny fail and the others pass"
            );
            fs::write(project.site.join(manifest), Local::origin(manifest))
                .expect("the manifest without lints");
            let after = live.get("/");
            assert_eq!(
                (after.status, after.body.as_str()),
                (200, "1"),
                "{case} {way}: without [lints], without a restart\n{}",
                live.told()
            );
        }
    }
    let unbuilt = Local::project("lints-unbuilt");
    unbuilt.manifest(&Local::origin("Cargo.toml").replace("[dependencies]", "[dev-dependencies]"));
    fs::write(
        unbuilt.site.join("index.rs"),
        "pub fn run() -> i32 {\n    42\n}\n",
    )
    .expect("a page");
    fs::write(
        unbuilt.site.join("mylib/Cargo.toml"),
        format!(
            "{}\n[lints.rust]\ndead_code = \"deny\"\n",
            Local::origin("mylib/Cargo.toml")
        ),
    )
    .expect("the manifest with lints");
    unbuilt.locked();
    let native = unbuilt.native();
    let live = unbuilt.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, native.as_str()),
        "a library that is not compiled brings no lints\n{}",
        live.told()
    );
}

#[test]
fn a_local_library_named_patch_replace_or_lints_answers_like_native_rust_and_every_spelling_of_patch_and_replace_is_refused()
 {
    let project = Project::lay(
        "names-of-tables",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"named-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\nkeywords = [\"patch\", \"replace\", \"lints\"]\ndescription = \"\"\"\n[patch.crates-io]\nlints = 1\n\"\"\"\n\n[lib]\npath = \"index.rs\"\n\n[package.metadata.lints]\npatch = { replace = [{ lints = 1 }, \"]\"] }\n\n[dependencies]\npatch = { path = \"patch\" }\nreplace = { path = \"replace\" }\n\n[dependencies.lints]\npath = \"lints\"\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    patch::value() + replace::value() + lints::value()\n}\n",
            ),
            (
                "src/main.rs",
                "fn main() {\n    println!(\"{}\", named_page::run());\n}\n",
            ),
            ("rust-toolchain.toml", &Local::origin("rust-toolchain.toml")),
            (
                "patch/Cargo.toml",
                "[package]\nname = \"patch\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("patch/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            (
                "replace/Cargo.toml",
                "[package]\nname = \"replace\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("replace/src/lib.rs", "pub fn value() -> i32 {\n    20\n}\n"),
            (
                "lints/Cargo.toml",
                "[package]\nname = \"lints\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("lints/src/lib.rs", "pub fn value() -> i32 {\n    300\n}\n"),
        ],
    );
    project.locked();
    let manifest = fs::read_to_string(project.site.join("Cargo.toml")).expect("the manifest");
    let native = project.native();
    assert_eq!(
        native, "321",
        "natively the three libraries are ordinary names"
    );
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, native.as_str()),
        "{}",
        live.told()
    );
    let lints = "";
    let inherited = "a workspace with members is not supported yet";
    let patch = "names `patch`";
    let replace = "names `replace`";
    for (table, named) in [
        ("[lints.rust]\ndead_code = \"deny\"\n", lints),
        ("[ \"l\\u0069nts\" . rust ]\ndead_code = \"deny\"\n", lints),
        ("[lints]\nrust = { dead_code = \"deny\" }\n", lints),
        (
            "[lints]\nworkspace = true\n\n[workspace.lints.rust]\ndead_code = \"deny\"\n",
            inherited,
        ),
        ("[workspace]\nlints.rust.dead_code = \"deny\"\n", inherited),
        (
            "[workspace]\nlints = { rust = { dead_code = \"deny\" } }\n",
            inherited,
        ),
        (
            "[patch.crates-io]\nstrsim = { path = \"/nonexistent/strsim\" }\n",
            patch,
        ),
        (
            "[patch.'crates-io'.strsim]\npath = \"/nonexistent/strsim\"\n",
            patch,
        ),
        (
            "[replace]\n\"strsim:0.11.1\" = { path = \"/nonexistent/strsim\" }\n",
            replace,
        ),
    ] {
        project.manifest(&format!("{manifest}\n{table}"));
        match named.is_empty() {
            true => {
                let taken = live.get("/");
                assert_eq!(
                    (taken.status, taken.body.as_str()),
                    (200, project.native().as_str()),
                    "{table}: the levels of [lints] are taken as cargo run takes them\n{}",
                    live.told()
                );
            }
            false => Flagged::refused(&live, table, named),
        }
        project.manifest(&manifest);
        let back = live.get("/");
        assert_eq!(
            (back.status, back.body.as_str()),
            (200, native.as_str()),
            "after {table}\n{}",
            live.told()
        );
    }
    for (line, named) in [
        ("lints.rust.dead_code = \"deny\"\n", lints),
        ("lints = { rust = { dead_code = \"deny\" } }\n", lints),
        (
            "patch.crates-io.strsim = { path = \"/nonexistent/strsim\" }\n",
            patch,
        ),
        (
            "patch = { crates-io = { strsim = { path = \"/nonexistent/strsim\" } } }\n",
            patch,
        ),
        (
            "\"replace\" = { \"strsim:0.11.1\" = { path = \"/nonexistent/strsim\" } }\n",
            replace,
        ),
    ] {
        project.manifest(&format!("{line}{manifest}"));
        match named.is_empty() {
            true => {
                let taken = live.get("/");
                assert_eq!(
                    (taken.status, taken.body.as_str()),
                    (200, project.native().as_str()),
                    "{line}: the levels of [lints] are taken as cargo run takes them\n{}",
                    live.told()
                );
            }
            false => Flagged::refused(&live, line, named),
        }
    }
}

struct Flagged;

impl Flagged {
    const FLAGS: &'static str = "rustflags = [\"--cfg\", \"fast\"]\n";
    const BOTH: &'static str =
        "pub fn run() -> i32 {\n    (if cfg!(fast) { 100 } else { 0 }) + mylib::value()\n}\n";
    const SHARED: &'static str =
        "pub fn value() -> i32 {\n    if cfg!(fast) { 10 } else { 1 }\n}\n";
    const UNACCEPTED: [(&'static str, &'static str); 9] = [
        ("-C target-cpu=native", "-C target-cpu"),
        ("-C link-arg=-s", "-C link-arg"),
        ("-C linker=cc", "-C linker"),
        ("-C panic=abort", "-C panic"),
        ("-C opt-level=3", "-C opt-level"),
        ("-C codegen-units=1", "-C codegen-units"),
        ("-Zthreads=2", "-Z threads"),
        ("--emit=asm", "--emit"),
        ("-g", "-g"),
    ];

    fn foreign() -> bool {
        std::env::var("RUSTERPRET_TARGET")
            .is_ok_and(|target| !target.is_empty() && target != env!("RUSTERPRET_HOST"))
    }

    fn laid(name: &str) -> Project {
        let project = Local::project(name);
        fs::write(project.site.join("index.rs"), Self::BOTH).expect("a page that asks for cfg");
        fs::write(project.site.join(Local::LIBRARY), Self::SHARED)
            .expect("a library that asks for cfg");
        project
    }

    fn host(project: &Project) -> String {
        let told = Command::new("rustc")
            .arg("-vV")
            .current_dir(&project.site)
            .output()
            .expect("rustc runs");
        String::from_utf8_lossy(&told.stdout)
            .lines()
            .find_map(|line| line.strip_prefix("host: "))
            .expect("the host of the toolchain")
            .to_owned()
    }

    fn native(project: &Project, case: &str, settings: &[(&str, &str)]) -> std::process::Output {
        let target = project.directory.join(format!("native-{case}"));
        project.cargo_with(
            &[
                "run",
                "--locked",
                "--offline",
                "-q",
                "--target-dir",
                target.to_str().expect("the folder of the native program"),
            ],
            settings,
        )
    }

    fn refused(live: &Live, case: &str, named: &str) {
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{case}: {}",
            reply.body
        );
        assert!(reply.body.contains(named), "{case}: {}", reply.body);
    }
}

#[test]
fn flags_for_the_compiler_in_a_configuration_of_cargo_apply_as_cargo_run_and_others_are_refused_with_their_name()
 {
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        let project = Flagged::laid(&format!("flags-configured-{way}"));
        let host = Flagged::host(&project);
        let unflagged = Project::succeeded(Flagged::native(&project, "unflagged", &[]));
        assert_eq!(unflagged, "1", "natively no flag is set");
        let live = project.serve(options, &Project::TOKEN);
        let first = live.get("/");
        assert_eq!(
            (first.status, first.body.as_str()),
            (200, unflagged.as_str()),
            "{way}: {}",
            live.told()
        );
        let cases = [
            (
                "build",
                format!("[build]\n{}", Flagged::FLAGS),
                String::from("the configuration of cargo sets build.rustflags"),
            ),
            (
                "build-text",
                String::from("[build]\nrustflags = \"--cfg fast\"\n"),
                String::from("the configuration of cargo sets build.rustflags"),
            ),
            (
                "target",
                format!("[target.{host}]\n{}", Flagged::FLAGS),
                format!("the configuration of cargo sets target.{host}.rustflags"),
            ),
            (
                "target-cfg",
                format!("[target.'cfg(all())']\n{}", Flagged::FLAGS),
                String::from("the configuration of cargo sets target.cfg(all()).rustflags"),
            ),
        ];
        let configuration = project.site.join(".cargo/config.toml");
        for (case, content, named) in &cases {
            Live::put(&configuration, content.as_bytes());
            let native = Project::succeeded(Flagged::native(&project, case, &[]));
            assert_eq!(
                native, "110",
                "{way} {case}: natively the flags apply to the page and to the library"
            );
            if case.starts_with("target") && Flagged::foreign() {
                Flagged::refused(
                    &live,
                    &format!("{way} {case}"),
                    "another target than this machine",
                );
                fs::remove_file(&configuration).expect("the configuration taken back");
                continue;
            }
            let flagged = live.get("/");
            assert_eq!(
                (flagged.status, flagged.body.as_str()),
                (200, native.as_str()),
                "{way} {case}: the flags apply as cargo run applies them\n{}",
                live.told()
            );
            for (flag, shown) in Flagged::UNACCEPTED {
                let unaccepted = content.replace("--cfg fast", flag).replace(
                    "[\"--cfg\", \"fast\"]",
                    &format!("{:?}", flag.split(' ').collect::<Vec<_>>()),
                );
                assert_ne!(&unaccepted, content);
                Live::put(&configuration, unaccepted.as_bytes());
                Flagged::refused(
                    &live,
                    &format!("{way} {case} {flag}"),
                    &format!("{named} with {shown}"),
                );
            }
            fs::remove_file(&configuration).expect("the configuration taken back");
            let back = live.get("/");
            assert_eq!(
                (back.status, back.body.as_str()),
                (200, unflagged.as_str()),
                "{way} {case}: without the configuration\n{}",
                live.told()
            );
        }
        Live::put(
            &configuration,
            b"[build]\ntarget = \"wasm32-unknown-unknown\"\n",
        );
        let elsewhere = Flagged::native(&project, "elsewhere", &[]);
        assert!(
            !elsewhere.status.success(),
            "{way}: natively cargo run builds for the other target and does not answer {}",
            String::from_utf8_lossy(&elsewhere.stdout)
        );
        Flagged::refused(
            &live,
            &format!("{way} build.target"),
            "the configuration of cargo sets build.target to another target",
        );
    }
}

#[test]
fn flags_for_the_compiler_in_the_environment_of_the_server_apply_as_cargo_run_and_others_are_refused_with_their_name()
 {
    let open = Flagged::laid;
    let host = Flagged::host(&open("flags-environment-host"));
    let targeted = format!(
        "CARGO_TARGET_{}_RUSTFLAGS",
        host.to_uppercase().replace(['-', '.'], "_")
    );
    for (name, value) in [
        ("RUSTFLAGS", "--cfg fast"),
        ("CARGO_ENCODED_RUSTFLAGS", "--cfg\u{1f}fast"),
        ("CARGO_BUILD_RUSTFLAGS", "--cfg fast"),
        (targeted.as_str(), "--cfg fast"),
    ] {
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let project = open(&format!("flags-environment-{way}-{}", name.len()));
            let native = Project::succeeded(Flagged::native(&project, name, &[(name, value)]));
            assert_eq!(
                native, "110",
                "{name}: natively the flags apply to the page and to the library"
            );
            let mut settings = Project::TOKEN.to_vec();
            settings.push((name, value));
            let live = project.serve(options, &settings);
            if name == targeted && Flagged::foreign() && way != "interface" {
                Flagged::refused(
                    &live,
                    &format!("{name} {way}"),
                    "another target than this machine",
                );
                continue;
            }
            if way == "interface" {
                Flagged::refused(
                    &live,
                    &format!("{name} {way}"),
                    "a setting of cargo in the environment of the server, which a project behind the interface does not get",
                );
                continue;
            }
            let flagged = live.get("/");
            assert_eq!(
                (flagged.status, flagged.body.as_str()),
                (200, native.as_str()),
                "{name} {way}: the flags apply as cargo run applies them\n{}",
                live.told()
            );
            drop(live);
            for (index, (flag, shown)) in Flagged::UNACCEPTED.into_iter().enumerate() {
                let project = open(&format!(
                    "flags-environment-{way}-{}-unaccepted-{index}",
                    name.len()
                ));
                let separator = match name == "CARGO_ENCODED_RUSTFLAGS" {
                    true => "\u{1f}",
                    false => " ",
                };
                let unaccepted = flag.replace(' ', separator);
                let mut settings = Project::TOKEN.to_vec();
                settings.push((name, unaccepted.as_str()));
                let live = project.serve(options, &settings);
                Flagged::refused(
                    &live,
                    &format!("{name} {way} {flag}"),
                    &format!("the environment of the server sets {name} with {shown}"),
                );
            }
        }
    }
    let other = [("CARGO_BUILD_TARGET", "wasm32-unknown-unknown")];
    let project = open("flags-environment-target");
    assert!(
        !Flagged::native(&project, "elsewhere", &other)
            .status
            .success(),
        "natively cargo run builds for the other target"
    );
    let live = project.serve(&[], &other);
    Flagged::refused(
        &live,
        "CARGO_BUILD_TARGET",
        "the environment of the server sets CARGO_BUILD_TARGET to another target",
    );
}

#[test]
fn every_accepted_flag_for_the_compiler_answers_as_cargo_run_with_it_and_without_it() {
    let overflow =
        "pub fn run() -> i32 {\n    std::hint::black_box(i32::MAX) + mylib::value()\n}\n";
    let asserting =
        "pub fn run() -> i32 {\n    i32::from(cfg!(debug_assertions)) + mylib::value()\n}\n";
    let unused = "fn unused() -> i32 {\n    2\n}\n\npub fn run() -> i32 {\n    mylib::value()\n}\n";
    let denying = "#![deny(dead_code)]\n\nfn unused() -> i32 {\n    2\n}\n\npub fn run() -> i32 {\n    mylib::value()\n}\n";
    let checked =
        "pub fn run() -> i32 {\n    (if cfg!(fast) { 100 } else { 0 }) + mylib::value()\n}\n";
    let cases: [(&str, &str, &str); 10] = [
        ("warn", unused, "[\"-W\", \"dead_code\"]"),
        ("force-warn", denying, "[\"--force-warn\", \"dead_code\"]"),
        ("overflow", overflow, "[\"-C\", \"overflow-checks=off\"]"),
        ("overflow-on", overflow, "[\"-C\", \"overflow-checks=on\"]"),
        (
            "assertions",
            asserting,
            "[\"-C\", \"debug-assertions=off\"]",
        ),
        ("deny", unused, "[\"-D\", \"dead_code\"]"),
        ("forbid", unused, "[\"--forbid\", \"dead_code\"]"),
        ("allow", denying, "[\"-A\", \"dead_code\"]"),
        ("cap", denying, "[\"--cap-lints\", \"allow\"]"),
        (
            "check-cfg",
            checked,
            "[\"--check-cfg\", \"cfg(fast)\", \"--cfg\", \"fast\", \"-D\", \"unexpected_cfgs\"]",
        ),
    ];
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        for (case, page, flags) in cases {
            let project = Local::project(&format!("flags-accepted-{way}-{case}"));
            fs::write(project.site.join("index.rs"), page).expect("the page of the case");
            let configuration = project.site.join(".cargo/config.toml");
            let live = project.serve(options, &Project::TOKEN);
            for (state, content) in [
                ("with", format!("[build]\nrustflags = {flags}\n")),
                ("without", String::new()),
            ] {
                Live::put(&configuration, content.as_bytes());
                let native = Flagged::native(&project, &format!("{case}-{state}"), &[]);
                let said = String::from_utf8_lossy(&native.stderr).into_owned();
                let reply = live.get("/");
                let label = format!("{way} {case} {state} the flags\n{said}\n{}", live.told());
                match (native.status.success(), said.contains("panicked at")) {
                    (true, _) => assert_eq!(
                        (reply.status, reply.body.as_str()),
                        (200, String::from_utf8_lossy(&native.stdout).trim()),
                        "{label}"
                    ),
                    (false, true) => assert_eq!(
                        (reply.status, reply.header("x-rusterpret-error")),
                        (500, "runtime"),
                        "{label}"
                    ),
                    (false, false) => {
                        assert_eq!(
                            (reply.status, reply.header("x-rusterpret-error")),
                            (500, "diagnostic"),
                            "{label}"
                        );
                        assert!(
                            said.contains("function `unused` is never used")
                                && reply.body.contains("function `unused` is never used"),
                            "{label}\n{}",
                            reply.body
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn flags_and_lints_beside_a_crate_from_crates_io_answer_as_cargo_run() {
    let page = "pub fn run() -> i32 {\n    let base = if cfg!(fast) { 100 } else { 0 };\n    match strsim::hamming(\"caf\u{e9}\", \"cafe\") {\n        Ok(distance) => base + distance as i32,\n        Err(_) => -1,\n    }\n}\n";
    let unused = "fn unused() -> i32 {\n    2\n}\n\n";
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        let project = Project::copied(&format!("flags-crate-{way}"));
        fs::write(project.site.join("index.rs"), page).expect("the page with the crate");
        let manifest = Project::origin("Cargo.toml");
        let configuration = project.site.join(".cargo/config.toml");
        let live = project.serve(options, &Project::TOKEN);
        let checked = "[build]\nrustflags = [\"--cfg\", \"fast\", \"--check-cfg\", \"cfg(fast)\", \"-D\", \"warnings\"]\n";
        let mut failed = Vec::new();
        for (case, flags, lints, source) in [
            ("plain", "", "", page.to_owned()),
            (
                "flags-unchecked",
                "[build]\nrustflags = [\"--cfg\", \"fast\", \"-D\", \"warnings\"]\n",
                "",
                page.to_owned(),
            ),
            ("flags", checked, "", page.to_owned()),
            ("flags-unused", checked, "", format!("{unused}{page}")),
            (
                "lints",
                "",
                "\n[lints.rust]\nwarnings = \"deny\"\n",
                page.to_owned(),
            ),
            (
                "lints-unused",
                "",
                "\n[lints.rust]\nwarnings = \"deny\"\n",
                format!("{unused}{page}"),
            ),
        ] {
            Live::put(&configuration, flags.as_bytes());
            project.manifest(&format!("{manifest}{lints}"));
            fs::write(project.site.join("index.rs"), &source).expect("the page of the case");
            let native = Flagged::native(&project, case, &[]);
            let said = String::from_utf8_lossy(&native.stderr).into_owned();
            let reply = live.get("/");
            let label = format!("{way} {case}\n{said}\n{}", live.told());
            match native.status.success() {
                true => assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, String::from_utf8_lossy(&native.stdout).trim()),
                    "{label}"
                ),
                false => {
                    let first = said
                        .lines()
                        .find(|line| line.starts_with("error"))
                        .expect("the first error of cargo run");
                    assert_eq!(
                        (reply.status, reply.header("x-rusterpret-error")),
                        (500, "diagnostic"),
                        "{label}"
                    );
                    assert!(reply.body.contains(first), "{label}\n{}", reply.body);
                    failed.push(case);
                }
            }
        }
        Live::put(&configuration, b"");
        project.manifest(&manifest);
        fs::write(project.site.join("index.rs"), page).expect("the page with the crate");
        for (flag, shown) in Flagged::UNACCEPTED {
            let words: Vec<&str> = flag.split(' ').collect();
            Live::put(
                &configuration,
                format!("[build]\nrustflags = {words:?}\n").as_bytes(),
            );
            Flagged::refused(
                &live,
                &format!("{way} {flag} beside a crate"),
                &format!("build.rustflags with {shown}"),
            );
        }
        assert_eq!(
            failed,
            ["flags-unchecked", "flags-unused", "lints", "lints-unused"],
            "{way}: the cases cargo run refuses to compile"
        );
    }
}

#[test]
fn a_variable_cargo_sets_for_the_compiler_answers_as_cargo_run_or_is_refused_with_its_name() {
    let asked = |name: &str| {
        format!(
            "pub fn run() -> String {{\n    format!(\"{{}} {{}}\", option_env!(\"{name}\").is_some(), mylib::value())\n}}\n"
        )
    };
    let shared = |name: &str| {
        format!("pub fn value() -> i32 {{\n    i32::from(option_env!(\"{name}\").is_some())\n}}\n")
    };
    let built = "which cargo and the toolchain set for the build itself";
    let withheld =
        "which cargo sets for the compiler and a project behind the interface does not get";
    let searched = match cfg!(target_vendor = "apple") {
        true => "DYLD_FALLBACK_LIBRARY_PATH",
        false => "LD_LIBRARY_PATH",
    };
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        let project = Local::project(&format!("environment-compiler-{way}"));
        let live = project.serve(options, &Project::TOKEN);
        for (name, natively) in [
            ("CARGO", true),
            (searched, false),
            ("CARGO_MAKEFLAGS", false),
        ] {
            for (file, content) in [("index.rs", asked(name)), (Local::LIBRARY, shared(name))] {
                fs::write(project.site.join("index.rs"), Local::origin("index.rs"))
                    .expect("the page restored");
                fs::write(
                    project.site.join(Local::LIBRARY),
                    Local::origin(Local::LIBRARY),
                )
                .expect("the library restored");
                fs::write(project.site.join(file), content).expect("the question");
                let reply = live.get("/");
                let label = format!("{way} {name} in {file}\n{}\n{}", reply.body, live.told());
                if way == "plain" && natively {
                    assert_eq!(
                        (reply.status, reply.body.as_str()),
                        (200, project.native().as_str()),
                        "{label}"
                    );
                    continue;
                }
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (501, "unsupported"),
                    "{label}"
                );
                let said = match way {
                    "plain" => built,
                    _ => withheld,
                };
                assert!(
                    reply.body.contains(&format!("for {name}, {said}")),
                    "{label}"
                );
            }
        }
    }
}

#[test]
fn behind_the_interface_a_question_for_a_variable_answers_alike_whether_the_server_has_it_or_not() {
    let asked = |name: &str| {
        format!(
            "pub fn run() -> String {{\n    format!(\"{{:?}} {{}}\", option_env!(\"{name}\"), mylib::value())\n}}\n"
        )
    };
    let shared = |name: &str| {
        format!("pub fn value() -> i32 {{\n    i32::from(option_env!(\"{name}\").is_some())\n}}\n")
    };
    let invented = "ZULIO_OPERATOR_KEY";
    let value = "kept-by-the-operator-41";
    let names = [
        "HOME",
        invented,
        "CARGO_FEATURE_LOUD",
        "CARGO_CFG_FAST",
        "CARGO_BIN_NAME",
        "CARGO_TARGET_DIR",
    ];
    let question = |project: &Project, file: &str, name: &str| {
        fs::write(project.site.join("index.rs"), Local::origin("index.rs"))
            .expect("the page restored");
        fs::write(
            project.site.join(Local::LIBRARY),
            Local::origin(Local::LIBRARY),
        )
        .expect("the library restored");
        let content = match file {
            "index.rs" => asked(name),
            _ => shared(name),
        };
        fs::write(project.site.join(file), content).expect("the question");
    };
    let with = Local::project("environment-server-with");
    let without = Local::project("environment-server-without");
    let mut set = Project::TOKEN.to_vec();
    set.extend(names.iter().skip(1).map(|name| (*name, value)));
    let holding = with.serve(&["--api"], &set);
    let lacking = without.served(&["--api"], &Project::TOKEN, &["HOME"]);
    for file in ["index.rs", Local::LIBRARY] {
        question(&with, file, invented);
        let emptied = Project::succeeded(Flagged::native(
            &with,
            &format!("emptied-{}", file.len()),
            &[],
        ));
        assert!(
            emptied.starts_with("None") || emptied == "0",
            "natively, without the variable: {emptied}"
        );
        for name in names {
            question(&with, file, name);
            question(&without, file, name);
            let (held, lacked) = (holding.get("/"), lacking.get("/"));
            let label = format!(
                "{name} in {file}\n{}\n{}\n{}\n{}",
                held.body,
                holding.told(),
                lacked.body,
                lacking.told()
            );
            assert_eq!(
                (held.status, held.body.as_str()),
                (200, emptied.as_str()),
                "the server has the variable\n{label}"
            );
            assert_eq!(
                (lacked.status, &lacked.body),
                (held.status, &held.body),
                "the server does not have the variable\n{label}"
            );
            assert!(!held.body.contains(value), "{label}");
        }
    }
    for (index, name) in names.iter().enumerate().skip(1) {
        let plain = Local::project(&format!("environment-server-plain-{index}"));
        question(&plain, "index.rs", name);
        let native = Project::succeeded(Flagged::native(
            &plain,
            &format!("held-{index}"),
            &[(name, value)],
        ));
        assert!(native.contains(value), "natively {name}: {native}");
        let live = plain.serve(&[], &[(name, value)]);
        let reply = live.get("/");
        if *name == "CARGO_TARGET_DIR" {
            assert!(
                reply.status == 501
                    && reply.body.contains(
                        "for CARGO_TARGET_DIR, which cargo and the toolchain set for the build itself"
                    ),
                "{}\n{}",
                reply.body,
                live.told()
            );
            continue;
        }
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "without the interface {name} reaches the page as natively\n{}",
            live.told()
        );
    }
}

#[test]
fn a_setting_of_cargo_in_the_environment_of_the_server_acts_as_cargo_run_or_is_refused_without_its_name()
 {
    let asserting = "pub fn run() -> String {\n    format!(\"{} {}\", cfg!(debug_assertions), mylib::value())\n}\n";
    let overflow =
        "pub fn run() -> i32 {\n    std::hint::black_box(i32::MAX) + mylib::value()\n}\n";
    let secret = "another-profile-7";
    for (index, (name, value, page)) in [
        ("CARGO_PROFILE_DEV_DEBUG_ASSERTIONS", "false", asserting),
        ("CARGO_PROFILE_DEV_OVERFLOW_CHECKS", "false", overflow),
        ("CARGO_PROFILE_DEV_OVERFLOW_CHECKS", "true", overflow),
        ("CARGO_PROFILE_DEV_OPT_LEVEL", "1", asserting),
        ("CARGO_PROFILE_DEV_PANIC", "abort", asserting),
        ("CARGO_PROFILE_DEV_RUSTFLAGS", "--cfg fast", asserting),
        ("CARGO_INCREMENTAL", "0", asserting),
        ("CARGO_ENCODED_RUSTDOCFLAGS", secret, asserting),
        ("RUSTC_BOOTSTRAP", "1", asserting),
        (
            "RUSTFLAGS",
            "",
            "pub fn run() -> i32 {\n    (if cfg!(fast) { 100 } else { 0 }) + mylib::value()\n}\n",
        ),
        (
            "CARGO_ENCODED_RUSTFLAGS",
            "",
            "pub fn run() -> i32 {\n    (if cfg!(fast) { 100 } else { 0 }) + mylib::value()\n}\n",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let project = Local::project(&format!("environment-setting-{way}-{index}"));
            fs::write(project.site.join("index.rs"), page).expect("the page of the case");
            if value.is_empty() {
                Live::put(
                    &project.site.join(".cargo/config.toml"),
                    b"[build]\nrustflags = [\"--cfg\", \"fast\"]\n",
                );
            }
            let mut settings = Project::TOKEN.to_vec();
            settings.push((name, value));
            let live = project.serve(options, &settings);
            let reply = live.get("/");
            let label = format!("{way} {name}={value}\n{}\n{}", reply.body, live.told());
            if way == "interface" {
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (501, "unsupported"),
                    "{label}"
                );
                assert!(reply.body.contains("a setting of cargo in the environment of the server, which a project behind the interface does not get"), "{label}");
                let logged = live.api("log", "{}").body;
                let described = live.api("describe", r#"{"page":"/"}"#).body;
                for (place, text) in [
                    ("the answer", &reply.body),
                    ("log", &logged),
                    ("describe", &described),
                ] {
                    assert!(
                        !text.contains(name) && !text.contains(secret),
                        "{name}: {place} of the interface names the variable or its value\n{text}"
                    );
                }
                continue;
            }
            if name.ends_with("_PANIC") {
                assert!(
                    reply.status == 501 && reply.body.contains("panic = \"abort\""),
                    "{label}"
                );
                continue;
            }
            let native = Flagged::native(&project, &format!("setting-{index}"), &[(name, value)]);
            let said = String::from_utf8_lossy(&native.stderr).into_owned();
            match (native.status.success(), said.contains("panicked at")) {
                (true, _) => assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, String::from_utf8_lossy(&native.stdout).trim()),
                    "{label}\n{said}"
                ),
                (false, true) => assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, "runtime"),
                    "{label}\n{said}"
                ),
                (false, false) => assert!(
                    reply.status == 500 || reply.status == 501,
                    "natively cargo run fails, and the page answers {}\n{label}\n{said}",
                    reply.status
                ),
            }
        }
    }
}

#[test]
fn of_a_setting_of_the_compiler_given_twice_the_last_one_holds_as_for_cargo_run() {
    let overflow = "pub fn run() -> i32 {\n    std::hint::black_box(i32::MAX) + std::hint::black_box(1) + mylib::value()\n}\n";
    let asserting = "pub fn run() -> String {\n    format!(\"{} {}\", cfg!(debug_assertions), mylib::value())\n}\n";
    let mut outcomes = Vec::new();
    for (index, (flags, page)) in [
        ("-C overflow-checks=off -C overflow-checks=on", overflow),
        ("-C overflow-checks=on -C overflow-checks=off", overflow),
        ("-C debug-assertions=off -C debug-assertions=on", asserting),
        ("-C debug-assertions=on -C debug-assertions=off", asserting),
        ("-C overflow_checks=off", overflow),
        ("-C debug_assertions=off -C overflow-checks=on", overflow),
    ]
    .into_iter()
    .enumerate()
    {
        let project = Local::project(&format!("flags-twice-{index}"));
        fs::write(project.site.join("index.rs"), page).expect("the page of the case");
        let native = Flagged::native(&project, "twice", &[("RUSTFLAGS", flags)]);
        let said = String::from_utf8_lossy(&native.stderr).into_owned();
        let live = project.serve(&[], &[("RUSTFLAGS", flags)]);
        let reply = live.get("/");
        let label = format!("{flags}\n{said}\n{}\n{}", reply.body, live.told());
        match native.status.success() {
            true => {
                assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, String::from_utf8_lossy(&native.stdout).trim()),
                    "{label}"
                );
                outcomes.push(reply.body.clone());
            }
            false => {
                assert!(said.contains("panicked at"), "{label}");
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, "runtime"),
                    "{label}"
                );
                outcomes.push(String::from("panic"));
            }
        }
    }
    assert_eq!(
        outcomes,
        [
            "panic",
            "-2147483647",
            "true 1",
            "false 1",
            "-2147483647",
            "panic"
        ],
        "natively the last of two settings holds"
    );
}

#[test]
fn flags_in_the_environment_of_the_server_reach_no_compiler_before_they_are_refused() {
    let host = Flagged::host(&Local::project("flags-unread-host"));
    let targeted = format!(
        "CARGO_TARGET_{}_RUSTFLAGS",
        host.to_uppercase().replace(['-', '.'], "_")
    );
    let unknown = "--no-flag-of-the-compiler";
    for name in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
        targeted.as_str(),
    ] {
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let project = Local::project(&format!("flags-unread-{way}-{}", name.len()));
            let native = Flagged::native(&project, name, &[(name, unknown)]);
            assert!(
                !native.status.success(),
                "{name}: the control, cargo run with the flag fails"
            );
            let mut settings = Project::TOKEN.to_vec();
            settings.push((name, unknown));
            let live = project.serve(options, &settings);
            Flagged::refused(
                &live,
                &format!("{name} {way}"),
                &match way {
                    "interface" => String::from(
                        "a setting of cargo in the environment of the server, which a project behind the interface does not get",
                    ),
                    _ => format!("the environment of the server sets {name}"),
                },
            );
            let told = live.told();
            assert!(
                !told.contains(&unknown[2..]) && !told.contains("ended with exit status"),
                "{name} {way}: a call of cargo started the compiler with the flag before the refusal\n{told}"
            );
        }
    }
}

struct Profiled;

impl Profiled {
    const TOP: &'static str = "[package]\nname = \"profiled-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n";
    const MAIN: &'static str =
        "fn main() {\n    println!(\"{}\", profiled_page::run(i32::MAX));\n}\n";

    fn project(name: &str, profile: &str, page: &str) -> Project {
        let manifest = format!("{}\n[profile.dev]\n{profile}\n", Self::TOP);
        let project = Project::lay(
            name,
            &[
                ("Cargo.toml", manifest.as_str()),
                ("index.rs", page),
                ("src/main.rs", Self::MAIN),
                ("rust-toolchain.toml", &Local::origin("rust-toolchain.toml")),
            ],
        );
        project.locked();
        project
    }
}

#[test]
fn the_page_takes_overflow_checks_and_debug_assertions_from_its_profile_as_cargo_run() {
    for (name, profile, page, expected) in [
        (
            "profile-overflow",
            "overflow-checks = false",
            "pub fn run(x: i32) -> String {\n    format!(\"{} {}\", cfg!(debug_assertions), x * 2)\n}\n",
            "true -2",
        ),
        (
            "profile-assertions",
            "debug-assertions = false",
            "pub fn run(x: i32) -> String {\n    debug_assert!(x < 0, \"only with debug assertions\");\n    format!(\"{} {}\", cfg!(debug_assertions), x / 2)\n}\n",
            "false 1073741823",
        ),
        (
            "profile-optimized",
            "opt-level = 3\ndebug-assertions = false\noverflow-checks = false",
            "pub fn run(x: i32) -> String {\n    format!(\"{} {}\", cfg!(debug_assertions), x * 2)\n}\n",
            "false -2",
        ),
        (
            "profile-optimized-asserting",
            "opt-level = 1\noverflow-checks = false",
            "pub fn run(x: i32) -> String {\n    format!(\"{} {}\", cfg!(debug_assertions), x * 2)\n}\n",
            "true -2",
        ),
    ] {
        let project = Profiled::project(name, profile, page);
        let native = project.native();
        assert_eq!(native, expected, "{name}: natively");
        let live = project.serve(&[], &[]);
        let reply = live.get("/?x=2147483647");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "{name}\n{}",
            live.told()
        );
    }
}

#[test]
fn panic_abort_in_the_profile_is_refused_for_a_page_and_for_a_local_library() {
    let page = Profiled::project(
        "profile-abort",
        "panic = \"abort\"",
        "pub fn run(_: i32) -> String {\n    cfg!(panic = \"abort\").to_string()\n}\n",
    );
    assert_eq!(page.native(), "true", "Cargo applies the panic profile");
    let local = Local::project("local-abort");
    local.manifest(&format!(
        "{}\n[profile.dev]\npanic = \"abort\"\n",
        Local::origin("Cargo.toml")
    ));
    for (name, project) in [("page", &page), ("library", &local)] {
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name}: {}",
            reply.body
        );
        assert!(
            reply.body.contains(
                "the settings of the compiler ask for panic = \"abort\", which is not supported yet"
            ),
            "{name}: {}",
            reply.body
        );
    }
}

#[test]
fn a_variable_from_env_of_the_configuration_of_cargo_reaches_the_code_without_the_interface_as_natively()
 {
    let page = "pub fn run() -> String {\n    format!(\"{:?} {}\", option_env!(\"GREETING\"), mylib::value())\n}\n";
    let library = Local::origin(Local::LIBRARY).replace(
        "Counter { start: 0 }.next()",
        "Counter { start: 0 }.next() + option_env!(\"GREETING\").map_or(0, |text| text.len() as i32)",
    );
    assert_ne!(library, Local::origin(Local::LIBRARY));
    {
        let (name, options): (&str, &[&str]) = ("local-config-env", &[]);
        let project = Local::project(name);
        Live::put(
            &project.home.join("config.toml"),
            format!(
                "{}\n[env]\nGREETING = \"hallo\"\n",
                fs::read_to_string(project.home.join("config.toml")).expect("the configuration")
            )
            .as_bytes(),
        );
        fs::write(project.site.join("index.rs"), page).expect("the page that asks");
        assert_eq!(
            project.native(),
            "Some(\"hallo\") 1",
            "{name}: natively [env] applies"
        );
        let live = project.serve(options, &Project::TOKEN);
        for (file, content) in [("index.rs", page), (Local::LIBRARY, library.as_str())] {
            fs::write(project.site.join(file), content).expect("the question for [env]");
            if file == Local::LIBRARY {
                fs::write(project.site.join("index.rs"), Local::origin("index.rs"))
                    .expect("the page restored");
            }
            let reply = live.get("/");
            assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, project.native().as_str()),
                "{name} {file}: without the interface [env] applies as natively\n{}",
                live.told()
            );
        }
    }
}

#[test]
fn two_pages_in_two_analysis_processes_both_answer_anew_after_a_change_of_their_library() {
    let project = Local::project("local-two-processes");
    fs::write(
        project.site.join("other.rs"),
        "pub fn run() -> i32 {\n    mylib::value() * 10\n}\n",
    )
    .expect("a second page");
    let gate = Gate::open();
    let live = gate.waved(|| project.serve(&[], &[("RUSTERPRET_GATE", gate.address.as_str())]));
    thread::scope(|scope| {
        let first = scope.spawn(|| live.get("/"));
        let second = scope.spawn(|| live.get("/other"));
        let held = [gate.any(), gate.any()];
        let mut pages: Vec<String> = held.iter().map(|held| held.page.clone()).collect();
        pages.sort();
        assert_eq!(
            pages,
            ["index.rs", "other.rs"],
            "both analyses are held at once, so two analysis processes work"
        );
        for both in held {
            both.release();
        }
        let (first, second) = (first.join().expect("/"), second.join().expect("/other"));
        assert_eq!(
            [(first.status, first.body), (second.status, second.body)],
            [(200, String::from("1")), (200, String::from("10"))],
            "{}",
            live.told()
        );
    });
    for step in [3, 4] {
        Local::change(&project, step);
        let released = gate.waved(|| [live.get("/"), live.get("/other")]);
        assert_eq!(
            released.map(|reply| (reply.status, reply.body)),
            [(200, step.to_string()), (200, (step * 10).to_string())],
            "{}",
            live.told()
        );
    }
}

#[test]
fn a_library_target_of_the_page_s_package_outside_its_folder_is_refused_and_nothing_is_written() {
    let project = Project::copied("crate-page-target");
    let created = project.directory.join("victims").join("created");
    let climbed = format!(
        "{}{}",
        "../".repeat(40),
        created
            .join("lib.rs")
            .display()
            .to_string()
            .trim_start_matches('/')
    );
    let manifest = Project::origin("Cargo.toml")
        .replace("path = \"index.rs\"", &format!("path = {climbed:?}"));
    assert_ne!(manifest, Project::origin("Cargo.toml"));
    let live = project.serve(&["--api"], &Project::TOKEN);
    let written = format!(
        "{{\"file\":\"Cargo.toml\",\"content\":{}}}",
        Wire::quoted(&manifest)
    );
    assert_eq!(live.api("write", &written).status, 200);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(
        reply
            .body
            .contains("the library target of the page's package must lie inside its folder"),
        "{}",
        reply.body
    );
    assert!(
        !created.exists(),
        "a folder outside was created\n{}",
        live.told()
    );
}

#[test]
fn a_generic_function_a_const_a_static_and_a_type_with_drop_of_a_local_library_change_alone_like_native_rust()
 {
    let library = |factor: i32, add: i64, step: i32, base: i32, name: &str, left: i32| {
        format!(
            "use std::cell::Cell;\n\npub const STEP: i32 = {step};\npub static BASE: i32 = {base};\npub static NAME: &str = \"{name}\";\n\npub fn scaled<T: Into<i64>>(x: T) -> i64 {{\n    x.into() * {factor}\n}}\n\npub struct Wrap<T>(pub T);\n\nimpl<T: Copy + Into<i64>> Wrap<T> {{\n    pub fn get(&self) -> i64 {{\n        self.0.into() + {add}\n    }}\n}}\n\npub struct Item<'a>(pub &'a Cell<i32>);\n\nimpl Drop for Item<'_> {{\n    fn drop(&mut self) {{\n        self.0.set(self.0.get() + {left});\n    }}\n}}\n\npub fn dropped() -> i32 {{\n    let count = Cell::new(0);\n    let items = vec![Item(&count), Item(&count)];\n    drop(items);\n    count.get()\n}}\n\npub fn base() -> i32 {{\n    BASE\n}}\n\npub fn value() -> i32 {{\n    1\n}}\n"
        )
    };
    let page = "use std::cell::Cell;\n\npub fn run() -> String {\n    let count = Cell::new(0);\n    drop(Some(shaped::Item(&count)));\n    format!(\n        \"{} {} {} {} {} {} {} {}\",\n        shaped::scaled(5i32),\n        shaped::Wrap(7u8).get(),\n        shaped::STEP,\n        shaped::BASE,\n        shaped::base(),\n        shaped::NAME,\n        shaped::dropped(),\n        count.get()\n    )\n}\n";
    let first = library(2, 1, 1, 10, "a", 1);
    let shape = Reshape::open(
        "local-generic",
        &[("index.rs", page), (Reshape::LIBRARY, &first)],
    );
    assert_eq!(
        shape.compared("the first state").as_deref(),
        Some("10 8 1 10 10 a 2 1")
    );
    let states = [
        (3, 1, 1, 10, "a", 1, "15 8 1 10 10 a 2 1"),
        (3, 100, 1, 10, "a", 1, "15 107 1 10 10 a 2 1"),
        (3, 100, 2, 10, "a", 1, "15 107 2 10 10 a 2 1"),
        (3, 100, 2, 20, "a", 1, "15 107 2 20 20 a 2 1"),
        (3, 100, 2, 20, "b", 1, "15 107 2 20 20 b 2 1"),
        (3, 100, 2, 20, "b", 5, "15 107 2 20 20 b 10 5"),
        (2, 1, 1, 10, "a", 1, "10 8 1 10 10 a 2 1"),
        (3, 100, 2, 20, "b", 5, "15 107 2 20 20 b 10 5"),
    ];
    for (factor, add, step, base, name, left, expected) in states {
        shape.put(
            Reshape::LIBRARY,
            Some(&library(factor, add, step, base, name, left)),
        );
        assert_eq!(
            shape
                .compared(&format!(
                    "factor {factor}, add {add}, step {step}, base {base}, name {name}, drop {left}"
                ))
                .as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn a_page_whose_package_names_its_library_a_cdylib_runs_with_the_settings_of_that_unit() {
    let manifest = format!(
        "{}crate-type = [\"cdylib\"]\n\n[features]\ndefault = [\"wide\"]\nwide = []\n",
        Profiled::TOP
    );
    let project = Project::lay(
        "profile-cdylib",
        &[
            ("Cargo.toml", manifest.as_str()),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    if cfg!(feature = \"wide\") { 7 } else { 0 }\n}\n",
            ),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, "7"),
        "{}",
        live.told()
    );
    project.manifest(&format!("{}proc-macro = true\n", Profiled::TOP));
    project.refused(
        &live,
        "profiled-page 0.1.0 is a procedural macro, which the compiler would run natively",
    );
}

#[test]
fn while_the_interface_is_on_any_env_of_a_configuration_refuses_the_project_with_one_answer() {
    let said =
        "a configuration of cargo sets `[env]`, which a project behind the interface does not get";
    let pages = [
        (
            "set",
            "pub fn run() -> String {\n    format!(\"{:?} {}\", option_env!(\"GREETING\"), mylib::value())\n}\n",
        ),
        (
            "unset",
            "pub fn run() -> String {\n    format!(\"{:?} {}\", option_env!(\"GREETINH\"), mylib::value())\n}\n",
        ),
        (
            "none",
            "pub fn run() -> String {\n    format!(\"None {}\", mylib::value())\n}\n",
        ),
    ];
    for place in ["home", "site"] {
        let project = Local::project(&format!("local-env-refused-{place}"));
        let kept = fs::read_to_string(project.home.join("config.toml")).expect("the configuration");
        let (file, plain) = match place {
            "home" => (project.home.join("config.toml"), kept.clone()),
            _ => (project.site.join(".cargo/config.toml"), String::new()),
        };
        let live = project.serve(&["--api"], &Project::TOKEN);
        let mut answers = Vec::new();
        for (asked, page) in pages {
            fs::write(project.site.join("index.rs"), page).expect("the page of the case");
            Live::put(
                &file,
                format!("{plain}\n[env]\nGREETING = \"hallo\"\n").as_bytes(),
            );
            let reply = live.get("/");
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (501, "unsupported"),
                "{place} {asked}: {}",
                reply.body
            );
            assert!(reply.body.contains(said), "{place} {asked}: {}", reply.body);
            for told in ["GREETING", "hallo", "config.toml"] {
                assert!(
                    !reply.body.contains(told),
                    "{place} {asked}: the answer names {told}\n{}",
                    reply.body
                );
            }
            let ran = live.api("run", Local::PAGE);
            let (status, body) = Section::answer(&Parsed::parse(&ran.body));
            assert_eq!(status, 501, "{place} {asked}: {body}");
            answers.push(reply.body.clone());
            Live::put(&file, plain.as_bytes());
            let back = live.get("/");
            assert_eq!(
                (back.status, back.body.as_str()),
                (200, "None 1"),
                "{place} {asked}: without [env], without a restart\n{}",
                live.told()
            );
        }
        assert!(
            answers.iter().all(|answer| *answer == answers[0]),
            "{place}: one answer, whatever the page asks for\n{answers:?}"
        );
    }
}

#[test]
fn a_diagnostic_of_an_outer_library_goes_when_only_the_inner_library_is_corrected() {
    let project = Chain::project("local-chain-diagnostic");
    fs::write(
        project.site.join(Chain::OUTER),
        "pub fn value(x: i32) -> i32 {\n    inner::fresh(x) + 1\n}\n",
    )
    .expect("the outer library that calls what the inner one lacks");
    let live = project.serve(&[], &[]);
    let lacking = live.get("/?x=4");
    assert_eq!(
        (lacking.status, lacking.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "{}",
        lacking.body
    );
    assert!(lacking.body.contains("error[E0425]"), "{}", lacking.body);
    fs::write(
        project.site.join(Chain::INNER),
        format!(
            "{}\npub fn fresh(x: i32) -> i32 {{\n    scaled(x) * 2\n}}\n",
            Chain::inner(10)
        ),
    )
    .expect("the inner library with the missing function");
    let native = project.native();
    assert_eq!(native, "83", "natively the project compiles now");
    let corrected = live.get("/?x=4");
    assert_eq!(
        (corrected.status, corrected.body.as_str()),
        (200, native.as_str()),
        "only a file of the inner library changed\n{}",
        live.told()
    );
}

#[test]
fn a_library_compiled_before_a_name_came_into_env_of_the_configuration_is_compiled_again_with_it() {
    let project = Local::project("local-env-later");
    let library = Local::origin(Local::LIBRARY).replace(
        "Counter { start: 0 }.next()",
        "Counter { start: 0 }.next() + option_env!(\"GREETING\").map_or(0, |text| text.len() as i32)",
    );
    assert_ne!(library, Local::origin(Local::LIBRARY));
    fs::write(project.site.join(Local::LIBRARY), library).expect("the library that asks");
    let live = project.serve(&[], &[]);
    let before = live.get("/");
    assert_eq!(
        (before.status, before.body.as_str()),
        (200, project.native().as_str()),
        "no configuration sets the name yet\n{}",
        live.told()
    );
    Live::put(
        &project.site.join(".cargo/config.toml"),
        b"[env]\nGREETING = \"hallo\"\n",
    );
    let native = project.native();
    assert_eq!(native, "6", "natively the name is set now");
    let after = live.get("/");
    assert_eq!(
        (after.status, after.body.as_str()),
        (200, native.as_str()),
        "the library was compiled before the configuration set the name\n{}",
        live.told()
    );
    fs::remove_file(project.site.join(".cargo/config.toml")).expect("the configuration removed");
    let native = project.native();
    assert_eq!(native, "1", "natively the name is gone again");
    let gone = live.get("/");
    assert_eq!(
        (gone.status, gone.body.as_str()),
        (200, native.as_str()),
        "the library was compiled while the configuration set the name\n{}",
        live.told()
    );
}

struct Counted;

impl Counted {
    const SOURCE: &'static str = include_str!("crates/rusterpret-test-counter-0.1.0/src/lib.rs");
    const TOP: &'static str = "[package]\nname = \"counted-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-counter = \"=0.1.0\"\n";
    const BOTH: &'static str = "[package]\nname = \"counted-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-counter = \"=0.1.0\"\nmylib = { path = \"mylib\" }\n";
    const MAIN: &'static str = "fn main() {\n    println!(\"{}\", counted_page::run());\n}\n";

    fn page(counted: &str) -> String {
        format!(
            "pub fn run() -> String {{\n    let made = vec![0u8; 12345];\n    format!(\"{{}} {{}}\", made.len(), {counted})\n}}\n"
        )
    }

    fn project(name: &str, manifest: &str, page: &str, library: Option<&str>) -> Project {
        let mut files = vec![
            ("Cargo.toml", manifest),
            ("index.rs", page),
            ("src/main.rs", Self::MAIN),
            (
                "mylib/Cargo.toml",
                "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
        ];
        let toolchain = Local::origin("rust-toolchain.toml");
        files.push(("rust-toolchain.toml", toolchain.as_str()));
        if let Some(library) = library {
            files.push(("mylib/src/lib.rs", library));
        }
        let project = Project::lay(name, &files);
        project.locked();
        project
    }

    fn failed(project: &Project) -> String {
        let target = project.directory.join("native").display().to_string();
        let output = project.cargo(&[
            "run",
            "--locked",
            "--offline",
            "-q",
            "--target-dir",
            &target,
        ]);
        assert!(
            !output.status.success(),
            "natively the program does not build"
        );
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

#[test]
fn a_global_allocator_in_a_local_library_or_a_crate_from_crates_io_runs_as_natively_and_two_give_the_diagnostic_of_the_compiler()
 {
    let library = Local::project("allocator-library");
    Live::put(
        &library.site.join(Local::LIBRARY),
        Counted::SOURCE.as_bytes(),
    );
    Live::put(
        &library.site.join("index.rs"),
        Counted::page("mylib::seen()").as_bytes(),
    );
    let crate_page = Counted::page("rusterpret_test_counter::seen()");
    let from_crates = Counted::project("allocator-crate", Counted::TOP, &crate_page, None);
    for (name, project) in [
        ("a local library", &library),
        ("a crate from crates.io", &from_crates),
    ] {
        let native = project.native();
        assert_eq!(native, "12345 1", "{name}: natively the allocator counts");
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "{name}: the allocator of the program\n{}",
            live.told()
        );
    }

    let own = format!(
        "{}\npub fn run() -> String {{\n    format!(\"{{}} {{}}\", seen(), mylib::seen())\n}}\n",
        Counted::SOURCE
    );
    let page_and_library = Local::project("allocator-page-and-library");
    Live::put(
        &page_and_library.site.join(Local::LIBRARY),
        Counted::SOURCE.as_bytes(),
    );
    Live::put(&page_and_library.site.join("index.rs"), own.as_bytes());
    let library_and_crate = Counted::project(
        "allocator-library-and-crate",
        Counted::BOTH,
        &Counted::page("mylib::seen() + rusterpret_test_counter::seen()"),
        Some(Counted::SOURCE),
    );
    let handler = Local::project("allocator-error-handler");
    Live::put(
        &handler.site.join("index.rs"),
        b"#![feature(alloc_error_handler)]\n\n#[alloc_error_handler]\nfn exhausted(_: std::alloc::Layout) -> ! {\n    loop {}\n}\n\npub fn run() -> i32 {\n    mylib::value()\n}\n",
    );
    for (name, project, named) in [
        (
            "the page and a local library",
            &page_and_library,
            "conflicts with global allocator in",
        ),
        (
            "a local library and a crate from crates.io",
            &library_and_crate,
            "conflicts with global allocator in",
        ),
        (
            "the page and the standard library",
            &handler,
            "conflicts with allocation error handler in",
        ),
    ] {
        let told = Counted::failed(project);
        assert!(told.contains(named), "{name}: natively\n{told}");
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{name}: {}",
            reply.body
        );
        assert!(reply.body.contains(named), "{name}: {}", reply.body);
    }
}

struct Listed;

impl Listed {
    const BUILD: [&'static str; 8] = [
        "PATH",
        "LD_LIBRARY_PATH",
        "DYLD_LIBRARY_PATH",
        "DYLD_FALLBACK_LIBRARY_PATH",
        "CARGO_MAKEFLAGS",
        "MAKEFLAGS",
        "MFLAGS",
        "CARGO_TARGET_DIR",
    ];

    fn names(told: &str) -> Vec<String> {
        let mut names = Vec::new();
        for line in told.lines() {
            let Some((_, call)) = line.split_once("Running `") else {
                continue;
            };
            if !call.contains("--crate-type lib") {
                continue;
            }
            let mut quoted = false;
            for word in call.split(' ') {
                if quoted {
                    quoted = !word.ends_with('\'');
                    continue;
                }
                let Some((name, value)) = word.split_once('=') else {
                    break;
                };
                if name.is_empty()
                    || !name
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
                {
                    break;
                }
                quoted = value.starts_with('\'') && (value.len() == 1 || !value.ends_with('\''));
                if !names.iter().any(|known| known == name) {
                    names.push(name.to_owned());
                }
            }
        }
        names
    }
}

#[test]
fn every_variable_cargo_sets_for_a_unit_reaches_the_page_as_natively_or_is_refused_by_name() {
    let project = Local::project("environment-listed");
    let target = project.directory.join("listed").display().to_string();
    let output = project.cargo(&[
        "check",
        "-vv",
        "--locked",
        "--offline",
        "--target-dir",
        &target,
    ]);
    let told = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{told}");
    let mut names = Listed::names(&told);
    let searched = match cfg!(target_vendor = "apple") {
        true => "DYLD_FALLBACK_LIBRARY_PATH",
        false => "LD_LIBRARY_PATH",
    };
    for expected in ["CARGO_PKG_NAME", "CARGO_PRIMARY_PACKAGE", searched] {
        assert!(
            names.iter().any(|name| name == expected),
            "cargo check -vv names {expected} for a library unit: {names:?}\n{told}"
        );
    }
    let jobserver = "CARGO_MAKEFLAGS";
    names.push(String::from(jobserver));
    let (built, handed): (Vec<String>, Vec<String>) = names
        .into_iter()
        .partition(|name| Listed::BUILD.contains(&name.as_str()));
    assert!(
        built.iter().any(|name| name == searched) && handed.len() > 10,
        "{built:?} {handed:?}"
    );
    let asked: Vec<String> = handed
        .iter()
        .map(|name| format!("(\"{name}\", option_env!(\"{name}\"))"))
        .collect();
    let page = format!(
        "pub fn run() -> String {{\n    format!(\"{{:?}}\", [{}])\n}}\n",
        asked.join(", ")
    );
    fs::write(project.site.join("index.rs"), page).expect("the page that asks for all of them");
    let native = project.native();
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, native.as_str()),
        "every variable cargo gives the unit and the build does not set for itself\n{}",
        live.told()
    );
    let bare = project.served(&[], &[], &[searched]);
    for (shell, live) in [
        ("as inherited", &live),
        ("without the path of the libraries", &bare),
    ] {
        for name in &built {
            let page = format!(
                "pub fn run() -> String {{\n    format!(\"{{:?}} {shell}\", option_env!(\"{name}\"))\n}}\n"
            );
            fs::write(project.site.join("index.rs"), page).expect("the page that asks");
            let reply = live.get("/");
            assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (501, "unsupported"),
                "{name}, the server started {shell}: the jobserver of cargo sets {jobserver}, cargo check -vv shows the others\n{}",
                reply.body
            );
            assert!(
                reply.body.contains(&format!(
                    "for {name}, which cargo and the toolchain set for the build itself"
                )),
                "{name}: {}",
                reply.body
            );
        }
    }
}

#[test]
fn a_local_library_compiled_five_times_leaves_one_library_and_one_file_of_dependencies() {
    let project = Project::lay(
        "local-tidy",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"tidy-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\ntidylib = { path = \"tidylib\" }\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    tidylib::value()\n}\n",
            ),
            (
                "tidylib/Cargo.toml",
                "[package]\nname = \"tidylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("tidylib/src/lib.rs", "pub fn value() -> i32 {\n    0\n}\n"),
        ],
    );
    project.locked();
    let live = project.serve(&[], &[]);
    let source = |value: &str| format!("pub fn value() -> i32 {{\n    {value}\n}}\n");
    for (step, value) in ["1", "2", "\"drei\"", "4", "5"].iter().enumerate() {
        fs::write(project.site.join("tidylib/src/lib.rs"), source(value))
            .expect("the change of the library");
        let reply = live.get("/");
        match *value == "\"drei\"" {
            true => assert_eq!(
                (reply.status, reply.header("x-rusterpret-error")),
                (500, "diagnostic"),
                "step {step}: {}",
                reply.body
            ),
            false => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, *value),
                "step {step}\n{}",
                live.told()
            ),
        }
    }
    let written: Vec<String> = fs::read_dir(Live::CACHE)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join("locals"))
        .flat_map(|locals| fs::read_dir(locals).into_iter().flatten().flatten())
        .flat_map(|folder| fs::read_dir(folder.path()).into_iter().flatten().flatten())
        .map(|file| file.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("libtidylib-") || name.starts_with("tidylib-"))
        .collect();
    let libraries = written
        .iter()
        .filter(|name| name.ends_with(".rmeta"))
        .count();
    let dependencies = written.iter().filter(|name| name.ends_with(".d")).count();
    assert_eq!(
        (libraries, dependencies, written.len()),
        (1, 1, 2),
        "{written:?}"
    );
}

struct Folded;

impl Folded {
    fn walked(shape: &Reshape, folder: &str, value: &str) {
        shape.walked(&[("1: part/mod.rs alone", &[], Some(value))]);
        fs::create_dir_all(shape.project.site.join(folder)).expect("the folder");
        let target = shape.project.directory.join("fresh").display().to_string();
        let native =
            shape
                .project
                .cargo(&["check", "--locked", "--offline", "--target-dir", &target]);
        let told = String::from_utf8_lossy(&native.stderr);
        assert!(
            !native.status.success() && told.contains("E0761"),
            "the compiler, freshly started, finds part.rs and part/mod.rs\n{told}"
        );
        let reply = shape.live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "2: a folder {folder} beside part/mod.rs\n{}",
            reply.body
        );
        assert!(reply.body.contains("E0761"), "{}", reply.body);
        fs::remove_dir(shape.project.site.join(folder)).expect("the folder removed");
        shape.walked(&[("3: the folder removed", &[], Some(value))]);
    }
}

#[test]
fn a_folder_with_the_name_of_a_module_file_beside_its_mod_rs_is_e0761_in_a_page_and_in_a_library() {
    let library = "mod part;\n\npub fn value() -> i32 {\n    part::v()\n}\n";
    let shape = Reshape::open(
        "local-folder-file",
        &[
            (Reshape::LIBRARY, library),
            ("shaped/src/part/mod.rs", &Reshape::valued(7)),
        ],
    );
    Folded::walked(&shape, "shaped/src/part.rs", "7");
    drop(shape);

    let page = "mod part;\n\npub fn run() -> i32 {\n    part::v() + shaped::value()\n}\n";
    let shape = Reshape::open(
        "local-folder-file-page",
        &[("index.rs", page), ("part/mod.rs", &Reshape::valued(5))],
    );
    Folded::walked(&shape, "part.rs", "6");
}

struct Reported;

impl Reported {
    const WARNED: &'static str = "warning: unused variable: `unbenutzt`";

    fn listed(live: &Live, operation: &str, arguments: &str) -> Vec<String> {
        let answer = Parsed::parse(&live.api(operation, arguments).body);
        Warned::listed(answer.get("diagnostics"))
            .into_iter()
            .filter(|line| line.contains("unbenutzt"))
            .collect()
    }

    fn walked(project: &Project, file: &str, asked: &str, page: &dyn Fn(i32) -> String) {
        let live = project.serve(&["--api"], &Project::TOKEN);
        let mut seen = None;
        for round in 0..4 {
            fs::write(project.site.join("index.rs"), page(round)).expect("the change of the page");
            let target = project.directory.join("native").display().to_string();
            let native = project.cargo(&["run", "--locked", "--offline", "--target-dir", &target]);
            let native = String::from_utf8_lossy(&native.stderr);
            assert!(
                native.contains(Self::WARNED),
                "round {round}: cargo run shows the warning every time\n{native}"
            );
            let ran = Self::listed(&live, "run", asked);
            let described = Self::listed(&live, "describe", Local::PAGE);
            assert_eq!(ran.len(), 1, "round {round}: {ran:?}\n{}", live.told());
            assert!(ran[0].contains(file), "round {round}: {ran:?}");
            assert_eq!(described, ran, "round {round}");
            match &seen {
                None => seen = Some(ran),
                Some(first) => assert_eq!(
                    &ran, first,
                    "round {round}: the same entry as the first time"
                ),
            }
            let printed = || format!("{}\n{}", live.told(), live.errors.shown());
            let deadline = Instant::now() + Duration::from_secs(10);
            while printed().matches(Self::WARNED).count() <= round as usize
                && Instant::now() < deadline
            {
                thread::sleep(Duration::from_millis(20));
            }
            assert_eq!(
                printed().matches(Self::WARNED).count(),
                round as usize + 1,
                "round {round}: the server log carries the warning of every preparation\n{}",
                printed()
            );
        }
    }
}

#[test]
fn the_warnings_of_a_local_library_that_is_taken_over_come_with_every_preparation_of_the_page() {
    let project = Local::project("local-warned-kept");
    let library = Local::origin(Local::LIBRARY).replace(
        "pub fn value() -> i32 {\n",
        "pub fn value() -> i32 {\n    let unbenutzt = 1;\n",
    );
    assert_ne!(library, Local::origin(Local::LIBRARY));
    fs::write(project.site.join(Local::LIBRARY), library).expect("the library with a warning");
    Reported::walked(&project, "mylib/src/lib.rs", Local::PAGE, &|round| {
        format!("pub fn run() -> i32 {{\n    mylib::value() + {round}\n}}\n")
    });

    let project = Chain::project("local-warned-inner");
    let inner = Chain::inner(10).replace(
        "pub fn scaled(x: i32) -> i32 {\n",
        "pub fn scaled(x: i32) -> i32 {\n    let unbenutzt = 1;\n",
    );
    assert_ne!(inner, Chain::inner(10));
    fs::write(project.site.join(Chain::INNER), inner).expect("the inner library with a warning");
    Reported::walked(
        &project,
        "inner/src/lib.rs",
        r#"{"page":"/","arguments":{"x":4}}"#,
        &|round| format!("pub fn run(x: i32) -> i32 {{\n    outer::value(x) + {round}\n}}\n"),
    );
}

#[test]
fn a_local_library_that_includes_a_file_of_a_source_no_longer_in_the_plan_is_compiled_again_behind_the_interface()
 {
    let shipped = Path::new(Project::CRATES)
        .join("rusterpret-test-shipped-0.1.0/src/part.rs")
        .display()
        .to_string();
    let project = Project::lay(
        "local-shipped",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"shipped-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-shipped = \"=0.1.0\"\nmylib = { path = \"mylib\" }\n",
            ),
            (
                "index.rs",
                "pub fn run() -> i32 {\n    mylib::value() + rusterpret_test_shipped::version()\n}\n",
            ),
            (
                "src/main.rs",
                "fn main() {\n    println!(\"{}\", shipped_page::run());\n}\n",
            ),
            ("rust-toolchain.toml", &Local::origin("rust-toolchain.toml")),
            (
                "mylib/Cargo.toml",
                "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "mylib/src/lib.rs",
                &format!("pub fn value() -> i32 {{\n    include!({shipped:?})\n}}\n"),
            ),
        ],
    );
    project.locked();
    assert_eq!(project.native(), "200");
    let live = project.serve(&["--api"], &Project::TOKEN);
    let first = live.get("/");
    assert_eq!(
        (first.status, first.body.as_str()),
        (200, "200"),
        "{}",
        live.told()
    );
    let copy = project.directory.join("vendored");
    let original = Path::new(Project::CRATES).join("rusterpret-test-shipped-0.1.0");
    for file in [
        ".cargo-checksum.json",
        "Cargo.toml",
        "src/lib.rs",
        "src/part.rs",
    ] {
        Live::put(
            &copy.join("rusterpret-test-shipped-0.1.0").join(file),
            &fs::read(original.join(file)).expect("a file of the test crate"),
        );
    }
    Live::put(
        &project.home.join("config.toml"),
        format!(
            "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = {:?}\n",
            copy.display().to_string()
        )
        .as_bytes(),
    );
    assert_eq!(
        project.native(),
        "200",
        "natively an absolute path reaches any file"
    );
    let after = live.get("/");
    assert_eq!(
        (after.status, after.header("x-rusterpret-error")),
        (500, "diagnostic"),
        "the crate comes from the copy now, so the interface no longer shows the sources of the first folder\n{}\n{}",
        after.body,
        live.told()
    );
    assert!(
        after
            .body
            .contains("the local library mylib does not compile")
            && after.body.contains("It was not shown")
            && after.body.contains("rusterpret-test-shipped-0.1.0"),
        "{}",
        after.body
    );
}

#[test]
fn an_outer_library_is_compiled_again_after_its_inner_library_when_the_name_of_the_inner_one_stays()
{
    let project = Chain::project("local-chain-fixed");
    let live = project.serve(
        &[],
        &[
            ("RUSTERPRET_GATE", "127.0.0.1:0"),
            ("RUSTERPRET_GATE_FIXED", "1"),
        ],
    );
    for factor in [10, 20, 30, 20] {
        Chain::change(&project, factor);
        let native = project.native();
        let reply = live.get("/?x=4");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "factor {factor}\n{}",
            live.told()
        );
    }
}

struct Lab;

impl Lab {
    const TEMPLATE: &'static str = include_str!("lab/lib.rs.tpl");
    const DRIVER: &'static str = include_str!("lab/driver.rs");
    const TOP: &'static str = "[package]\nname = \"probe-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nmylib = { path = \"mylib\" }\nprobe-gen = \"0.1\"\n";
    const LIB: &'static str = "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\nprobe-gen = \"0.1\"\n";
    const PAGES: [(&'static str, &'static str); 13] = [
        ("index", include_str!("lab/pages/index.rs")),
        ("a_array", include_str!("lab/pages/a_array.rs")),
        ("b_pointer", include_str!("lab/pages/b_pointer.rs")),
        ("c_dyn", include_str!("lab/pages/c_dyn.rs")),
        ("d_closure", include_str!("lab/pages/d_closure.rs")),
        ("e_const", include_str!("lab/pages/e_const.rs")),
        ("f_static", include_str!("lab/pages/f_static.rs")),
        ("g_local", include_str!("lab/pages/g_local.rs")),
        ("h_track", include_str!("lab/pages/h_track.rs")),
        ("i_drop", include_str!("lab/pages/i_drop.rs")),
        ("j_clone", include_str!("lab/pages/j_clone.rs")),
        ("k_crate", include_str!("lab/pages/k_crate.rs")),
        ("l_enum", include_str!("lab/pages/l_enum.rs")),
    ];
    const STATES: [(i32, usize, u8, bool, bool); 11] = [
        (2, 2, 0, false, false),
        (3, 2, 0, false, false),
        (3, 3, 0, false, false),
        (3, 3, 1, false, false),
        (3, 3, 2, false, false),
        (3, 3, 2, true, false),
        (2, 2, 0, false, false),
        (5, 2, 0, false, true),
        (2, 2, 0, false, true),
        (5, 3, 1, true, true),
        (2, 2, 0, false, false),
    ];
    const CHOSEN: [usize; 6] = [0, 1, 3, 4, 5, 6];
    const LIBRARY: &'static str = "mylib/src/lib.rs";

    fn library(state: usize) -> String {
        let (k, n, layout, wide, _) = Self::STATES[state];
        let (fields, init) = match layout {
            0 => ("a: u8,", "a: n as _"),
            1 => ("a: u64,", "a: n as _"),
            _ => ("a: u8,\n    b: u16,", "a: n as _, b: 7"),
        };
        Self::TEMPLATE
            .replace("@K@", &k.to_string())
            .replace("@N@", &n.to_string())
            .replace("@FIELDS@", fields)
            .replace("@INIT@", init)
            .replace("@BTYPE@", if wide { "u64" } else { "u8" })
    }

    fn states() -> Vec<usize> {
        match Random::rounds() >= 20_000 {
            true => (0..Self::STATES.len()).collect(),
            false => Self::CHOSEN.to_vec(),
        }
    }

    fn project(name: &str) -> Project {
        let first = Self::library(0);
        let toolchain = Local::origin("rust-toolchain.toml");
        let pages: Vec<(String, &str)> = Self::PAGES
            .iter()
            .map(|(page, source)| (format!("{page}.rs"), *source))
            .collect();
        let mut files: Vec<(&str, &str)> = vec![
            ("Cargo.toml", Self::TOP),
            ("src/main.rs", Self::DRIVER),
            ("rust-toolchain.toml", &toolchain),
            ("mylib/Cargo.toml", Self::LIB),
            (Self::LIBRARY, &first),
        ];
        files.extend(pages.iter().map(|(file, source)| (file.as_str(), *source)));
        let project = Project::lay(name, &files);
        project.locked();
        project
    }

    fn written(project: &Project, state: usize) {
        Live::put(
            &project.site.join(Self::LIBRARY),
            Self::library(state).as_bytes(),
        );
    }

    fn aged(project: &Project, state: usize) {
        if Self::STATES[state].4 {
            fs::File::options()
                .write(true)
                .open(project.site.join(Self::LIBRARY))
                .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(946_684_800)))
                .expect("an older time");
        }
    }

    fn natives(project: &Project, states: &[usize]) -> Vec<Vec<(String, String)>> {
        states
            .iter()
            .map(|state| {
                Self::written(project, *state);
                let output = project.native();
                Self::aged(project, *state);
                output
                    .lines()
                    .filter_map(|line| line.split_once('='))
                    .map(|(page, shown)| (page.to_owned(), shown.to_owned()))
                    .collect()
            })
            .collect()
    }

    fn walked(
        project: &Project,
        live: &Live,
        states: &[usize],
        natives: &[Vec<(String, String)>],
        run: &str,
    ) -> Vec<String> {
        let mut misses = Vec::new();
        for (state, native) in states.iter().zip(natives) {
            Self::written(project, *state);
            Self::aged(project, *state);
            for (page, _) in Self::PAGES {
                let expected = native
                    .iter()
                    .find(|(name, _)| name == page)
                    .map(|(_, shown)| shown.as_str());
                let target = match page {
                    "index" => String::from("/"),
                    other => format!("/{other}"),
                };
                let reply = live.get(&target);
                let same = match expected {
                    Some("PANIC") => reply.status != 200,
                    Some(text) => reply.status == 200 && reply.body == text,
                    None => reply.status != 200,
                };
                if !same {
                    misses.push(format!(
                        "{run}, state {state} {:?}, page {page}: natively {expected:?}, rusterpret {} {:?}",
                        Self::STATES[*state],
                        reply.status,
                        reply.body.chars().take(300).collect::<String>()
                    ));
                }
            }
        }
        misses
    }
}

#[test]
fn thirteen_pages_over_the_states_of_a_local_library_answer_like_native_rust_with_a_new_and_with_a_fixed_name()
 {
    let states = Lab::states();
    let natives = Lab::natives(&Lab::project("local-lab-native"), &states);
    let mut misses = Vec::new();
    for (name, run, settings) in [
        ("local-lab", "a new name at every compile", &[][..]),
        (
            "local-lab-fixed",
            "a fixed name",
            &[
                ("RUSTERPRET_GATE", "127.0.0.1:0"),
                ("RUSTERPRET_GATE_FIXED", "1"),
            ][..],
        ),
    ] {
        let project = Lab::project(name);
        let live = project.serve(&[], settings);
        misses.extend(Lab::walked(&project, &live, &states, &natives, run));
    }
    assert!(
        misses.is_empty(),
        "{} of {} comparisons differ:\n{}",
        misses.len(),
        states.len() * Lab::PAGES.len() * 2,
        misses.join("\n")
    );
}

#[test]
fn the_limits_of_the_diagnostics_hold_for_the_page_and_its_local_libraries_together() {
    let unused = |prefix: &str| -> String {
        (0..400)
            .map(|index| format!("    let {prefix}{index} = 1;\n"))
            .collect()
    };
    let project = Local::project("local-limits-together");
    fs::write(
        project.site.join(Local::LIBRARY),
        format!(
            "pub fn value() -> i32 {{\n{}    1\n}}\n",
            unused("unbenutzt")
        ),
    )
    .expect("a library with 400 warnings");
    fs::write(
        project.site.join("index.rs"),
        format!(
            "pub fn run() -> i32 {{\n{}    mylib::value()\n}}\n",
            unused("seite")
        ),
    )
    .expect("a page with 400 warnings");
    let live = project.serve(&["--api"], &Project::TOKEN);
    for round in 0..2 {
        if round == 1 {
            let page = fs::read_to_string(project.site.join("index.rs")).expect("the page");
            fs::write(project.site.join("index.rs"), format!("{page}\n")).expect("the page again");
        }
        let answer = Parsed::parse(&live.api("run", Local::PAGE).body);
        assert_eq!(
            answer.get("status"),
            &Parsed::Number(String::from("200")),
            "round {round}"
        );
        let diagnostics = answer.get("diagnostics");
        let items = diagnostics.get("items").items();
        let library = items
            .iter()
            .filter(|item| item.get("message").text().contains("unbenutzt"))
            .count();
        assert!(
            library > 0 && items.len() < 800 && diagnostics.get("truncated") == &Parsed::Flag(true),
            "round {round}: {} items, {library} of the library, of 800: the room of 128 KiB holds for both together",
            items.len()
        );
    }
}

struct Started;

impl Started {
    const LIBRARY: &'static str = "use std::sync::atomic::{AtomicI32, Ordering};\n\npub static STARTED: AtomicI32 = AtomicI32::new(0);\n\nextern \"C\" fn start() {\n    STARTED.store(5, Ordering::Relaxed);\n}\n\n#[used]\n#[unsafe(link_section = \".preinit_array\")]\nstatic START: extern \"C\" fn() = start;\n\npub fn value() -> i32 {\n    STARTED.load(Ordering::Relaxed)\n}\n";
    const PAGE: &'static str = "use std::sync::atomic::{AtomicI32, Ordering};\n\nstatic STARTED: AtomicI32 = AtomicI32::new(0);\n\nextern \"C\" fn start() {\n    STARTED.store(5, Ordering::Relaxed);\n}\n\n#[used]\n#[unsafe(link_section = \".init_array\")]\nstatic START: extern \"C\" fn() = start;\n\npub fn run() -> i32 {\n    STARTED.load(Ordering::Relaxed) + mylib::value() - 1\n}\n";
    const ENDING: &'static str = "extern \"C\" fn end() {\n    println!(\"ende\");\n}\n\n#[used]\n#[unsafe(link_section = \".fini_array\")]\nstatic END: extern \"C\" fn() = end;\n\npub fn run() -> i32 {\n    mylib::value()\n}\n";
    const PLACED: &'static str = "#[unsafe(link_section = \".data.mine\")]\npub static MINE: i32 = 4;\n\npub fn run() -> i32 {\n    MINE + mylib::value()\n}\n";
    const TOP: &'static str = "[package]\nname = \"counted-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-starter = \"=0.1.0\"\n";
    const STARTER: &'static str =
        "pub fn run() -> i32 {\n    rusterpret_test_starter::started()\n}\n";

    fn refused(project: &Project, named: &str, native: &str) {
        assert_eq!(project.native(), native, "{named}: natively");
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{named}: {}",
            reply.body
        );
        assert!(reply.body.contains(named), "{named}: {}", reply.body);
    }

    fn apple() {
        let placed = |name: &str, file: &str, text: &str, from: &str, to: &str| {
            let project = Local::project(name);
            assert!(text.contains(from), "{name}: {from}");
            Live::put(&project.site.join(file), text.replace(from, to).as_bytes());
            project
        };
        let answered = |project: &Project| {
            let live = project.serve(&[], &[]);
            let reply = live.get("/");
            (
                reply.status,
                reply.header("x-rusterpret-error").to_owned(),
                reply.body,
            )
        };
        let page = placed(
            "loader-page",
            "index.rs",
            Self::PAGE,
            "\".init_array\"",
            "\"__DATA,__mod_init_func\"",
        );
        let library = placed(
            "loader-library",
            Local::LIBRARY,
            Self::LIBRARY,
            "\".preinit_array\"",
            "\"__DATA,__mod_init_func\"",
        );
        Live::put(
            &library.site.join("index.rs"),
            b"pub fn run() -> i32 {\n    mylib::value()\n}\n",
        );
        let ending = placed(
            "loader-ending",
            "index.rs",
            Self::ENDING,
            "\".fini_array\"",
            "\"__DATA,__mod_term_func\"",
        );
        for (project, named) in [
            (
                &page,
                "a function the loader runs before main (`__DATA,__mod_init_func`), placed there by the static `START` of the page",
            ),
            (
                &library,
                "a function the loader runs before main (`__DATA,__mod_init_func`), placed there by the static `mylib::START` of the crate `mylib`",
            ),
            (
                &ending,
                "a function the loader runs after main (`__DATA,__mod_term_func`)",
            ),
        ] {
            let (status, kind, body) = answered(project);
            assert_eq!(
                (status, kind.as_str()),
                (501, "unsupported"),
                "{named}: {body}"
            );
            assert!(body.contains(named), "{named}: {body}");
        }
        let kept = placed(
            "loader-placed",
            "index.rs",
            Self::PLACED,
            "\".data.mine\"",
            "\"__DATA,__mine\"",
        );
        let (status, _, body) = answered(&kept);
        assert_eq!(
            (status, body.as_str()),
            (200, "5"),
            "a section the loader does not run stays allowed: `__DATA,__mine`"
        );
        let other = Local::project("loader-other");
        Live::put(&other.site.join("index.rs"), Self::PAGE.as_bytes());
        let (status, kind, body) = answered(&other);
        assert_eq!((status, kind.as_str()), (500, "diagnostic"), "{body}");
        assert!(
            body.contains("not a valid Mach-O section specifier"),
            "a section of another format is an error of the compiler for this target: {body}"
        );
    }
}

#[test]
fn a_function_the_loader_runs_before_or_after_main_is_refused_in_a_page_a_local_library_and_a_crate_from_crates_io()
 {
    if Foreign::apple() {
        Started::apple();
        return;
    }
    let page = Local::project("loader-page");
    Live::put(&page.site.join("index.rs"), Started::PAGE.as_bytes());
    Started::refused(
        &page,
        "a function the loader runs before main (`.init_array`), placed there by the static `START` of the page",
        "5",
    );

    let library = Local::project("loader-library");
    Live::put(
        &library.site.join(Local::LIBRARY),
        Started::LIBRARY.as_bytes(),
    );
    Live::put(
        &library.site.join("index.rs"),
        b"pub fn run() -> i32 {\n    mylib::value()\n}\n",
    );
    Started::refused(
        &library,
        "a function the loader runs before main (`.preinit_array`), placed there by the static `mylib::START` of the crate `mylib`",
        "5",
    );

    let from_crates = Counted::project("loader-crate", Started::TOP, Started::STARTER, None);
    Started::refused(
        &from_crates,
        "a function the loader runs before main (`.init_array.00200`), placed there by the static `rusterpret_test_starter::START` of the crate `rusterpret_test_starter`",
        "5",
    );

    let ending = Local::project("loader-ending");
    Live::put(&ending.site.join("index.rs"), Started::ENDING.as_bytes());
    Started::refused(
        &ending,
        "a function the loader runs after main (`.fini_array`)",
        "1\nende",
    );

    let placed = Local::project("loader-placed");
    Live::put(&placed.site.join("index.rs"), Started::PLACED.as_bytes());
    let legacy = Local::project("loader-legacy");
    Live::put(
        &legacy.site.join(Local::LIBRARY),
        Started::LIBRARY
            .replace("\".preinit_array\"", "\".ctors\"")
            .as_bytes(),
    );
    Live::put(
        &legacy.site.join("index.rs"),
        b"pub fn run() -> i32 {\n    mylib::value()\n}\n",
    );
    for (named, project, expected) in [
        ("`.data.mine`", &placed, "5"),
        (
            "`.ctors`, which the linker of the toolchain does not run",
            &legacy,
            "0",
        ),
    ] {
        let native = project.native();
        assert_eq!(native, expected, "{named}: natively");
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "a section the loader does not run stays allowed: {named}\n{}",
            live.told()
        );
    }
}

type Case = (
    &'static str,
    Vec<(String, String)>,
    &'static str,
    Option<&'static str>,
);

struct Assembled;

impl Assembled {
    const STARTED: &'static str = "use std::sync::atomic::{AtomicI32, Ordering};\n\npub static STARTED: AtomicI32 = AtomicI32::new(0);\n\npub extern \"C\" fn start() {\n    STARTED.store(5, Ordering::Relaxed);\n}\n";
    const GLOBAL: &'static str = "\ncore::arch::global_asm!(\n    \".pushsection .init_array,\\\"aw\\\"\",\n    \".balign 8\",\n    \".quad {start}\",\n    \".popsection\",\n    start = sym start,\n);\n";
    const NAKED: &'static str = "\n#[unsafe(naked)]\npub extern \"C\" fn trampoline() {\n    core::arch::naked_asm!(\n        \".pushsection .init_array,\\\"aw\\\"\",\n        \".balign 8\",\n        \".quad {start}\",\n        \".popsection\",\n        \"ret\",\n        start = sym start,\n    );\n}\n";
    const INLINE: &'static str = "\npub fn never() {\n    unsafe {\n        core::arch::asm!(\n            \".pushsection .init_array,\\\"aw\\\"\",\n            \".balign 8\",\n            \".quad {start}\",\n            \".popsection\",\n            start = sym start,\n        );\n    }\n}\n";
    const EMPTY: &'static str =
        "\ncore::arch::global_asm!(\".pushsection .text.mine,\\\"ax\\\"\", \".popsection\");\n";
    const GETPID: &'static str =
        "\n#[unsafe(no_mangle)]\npub extern \"C\" fn getpid() -> i32 {\n    4242\n}\n";
    const TOP: &'static str = "[package]\nname = \"counted-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-assembled = \"=0.1.0\"\nrusterpret-test-naked = \"=0.1.0\"\nrusterpret-test-getpid = \"=0.1.0\"\n";

    fn page(own: &str, body: &str) -> String {
        format!(
            "{}{own}\npub fn run() -> String {{\n    {body}\n}}\n",
            Self::STARTED
        )
    }

    fn library(own: &str) -> String {
        format!(
            "{}{own}\npub fn value() -> i32 {{\n    STARTED.load(Ordering::Relaxed)\n}}\n",
            Self::STARTED
        )
    }

    fn refused(name: &str, files: &[(&str, &str)], named: &str, native: Option<&str>) {
        let project = Counted::project(name, Self::TOP, "pub fn run() -> i32 {\n    1\n}\n", None);
        for (file, content) in files {
            Live::put(&project.site.join(file), content.as_bytes());
        }
        project.locked();
        match native {
            Some(expected) => assert_eq!(project.native(), expected, "{name}: natively"),
            None => {
                let told = Counted::failed(&project);
                assert!(
                    told.contains("_init"),
                    "{name}: natively the link fails\n{told}"
                );
            }
        }
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{name}: {}",
            reply.body
        );
        assert!(reply.body.contains(named), "{name}: {}", reply.body);
    }
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the assembly of these cases writes the sections of ELF"
)]
fn assembly_a_naked_function_and_a_fixed_symbol_name_are_refused_in_a_page_a_local_library_and_a_crate_from_crates_io()
 {
    let library_page = "pub fn run() -> String {\n    (mylib::value() * 10 + 1).to_string()\n}\n";
    let mylib = (
        "mylib/Cargo.toml",
        "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    let with_library = "[package]\nname = \"counted-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-assembled = \"=0.1.0\"\nrusterpret-test-naked = \"=0.1.0\"\nrusterpret-test-getpid = \"=0.1.0\"\nmylib = { path = \"mylib\" }\n";
    let global = "assembly at the level of the crate (`global_asm!`)";
    let naked = "a naked function, `";
    let inline = "inline assembly (`asm!`) in `";
    let fixed = "an item exported under a fixed symbol name (`getpid`)";
    let shown = "(STARTED.load(Ordering::Relaxed) * 10 + 1).to_string()";
    let cases: Vec<Case> = vec![
        (
            "loader-global-page",
            vec![(
                String::from("index.rs"),
                Assembled::page(Assembled::GLOBAL, shown),
            )],
            global,
            Some("51"),
        ),
        (
            "loader-naked-page",
            vec![(
                String::from("index.rs"),
                Assembled::page(Assembled::NAKED, shown),
            )],
            naked,
            Some("51"),
        ),
        (
            "loader-inline-page",
            vec![(
                String::from("index.rs"),
                Assembled::page(Assembled::INLINE, shown),
            )],
            inline,
            Some("51"),
        ),
        (
            "loader-empty-page",
            vec![(
                String::from("index.rs"),
                Assembled::page(Assembled::EMPTY, shown),
            )],
            global,
            Some("1"),
        ),
        (
            "loader-getpid-page",
            vec![(
                String::from("index.rs"),
                format!(
                    "{}\npub fn run() -> String {{\n    std::process::id().to_string()\n}}\n",
                    Assembled::GETPID
                ),
            )],
            fixed,
            Some("4242"),
        ),
        (
            "loader-init-page",
            vec![(
                String::from("index.rs"),
                String::from(
                    "#[unsafe(no_mangle)]\npub extern \"C\" fn _init() {}\n\npub fn run() -> String {\n    String::from(\"1\")\n}\n",
                ),
            )],
            "an item exported under a fixed symbol name (`_init`)",
            None,
        ),
        (
            "loader-export-page",
            vec![(
                String::from("index.rs"),
                String::from(
                    "#[unsafe(export_name = \"_init\")]\npub extern \"C\" fn early() {}\n\npub fn run() -> String {\n    String::from(\"1\")\n}\n",
                ),
            )],
            "an item exported under a fixed symbol name (`_init`), the function `early`",
            None,
        ),
        (
            "loader-global-library",
            vec![
                (String::from("Cargo.toml"), String::from(with_library)),
                (String::from(mylib.0), String::from(mylib.1)),
                (
                    String::from(Local::LIBRARY),
                    Assembled::library(Assembled::GLOBAL),
                ),
                (String::from("index.rs"), String::from(library_page)),
            ],
            global,
            Some("51"),
        ),
        (
            "loader-naked-library",
            vec![
                (String::from("Cargo.toml"), String::from(with_library)),
                (String::from(mylib.0), String::from(mylib.1)),
                (
                    String::from(Local::LIBRARY),
                    Assembled::library(Assembled::NAKED),
                ),
                (String::from("index.rs"), String::from(library_page)),
            ],
            naked,
            Some("51"),
        ),
        (
            "loader-inline-library",
            vec![
                (String::from("Cargo.toml"), String::from(with_library)),
                (String::from(mylib.0), String::from(mylib.1)),
                (
                    String::from(Local::LIBRARY),
                    Assembled::library(Assembled::INLINE),
                ),
                (String::from("index.rs"), String::from(library_page)),
            ],
            inline,
            Some("51"),
        ),
        (
            "loader-getpid-library",
            vec![
                (String::from("Cargo.toml"), String::from(with_library)),
                (String::from(mylib.0), String::from(mylib.1)),
                (
                    String::from(Local::LIBRARY),
                    format!(
                        "{}\npub fn value() -> u32 {{\n    std::process::id()\n}}\n",
                        Assembled::GETPID
                    ),
                ),
                (
                    String::from("index.rs"),
                    String::from("pub fn run() -> String {\n    mylib::value().to_string()\n}\n"),
                ),
            ],
            fixed,
            Some("4242"),
        ),
        (
            "loader-global-crate",
            vec![(
                String::from("index.rs"),
                String::from(
                    "pub fn run() -> String {\n    (rusterpret_test_assembled::started() * 10 + 1).to_string()\n}\n",
                ),
            )],
            "of the crate `rusterpret_test_assembled`",
            Some("51"),
        ),
        (
            "loader-naked-crate",
            vec![(
                String::from("index.rs"),
                String::from(
                    "pub fn run() -> String {\n    (rusterpret_test_naked::started() * 10 + 1).to_string()\n}\n",
                ),
            )],
            "a naked function, `rusterpret_test_naked::trampoline` of the crate `rusterpret_test_naked`",
            Some("51"),
        ),
        (
            "loader-getpid-crate",
            vec![(
                String::from("index.rs"),
                String::from(
                    "pub fn run() -> String {\n    rusterpret_test_getpid::id().to_string()\n}\n",
                ),
            )],
            "an item exported under a fixed symbol name (`getpid`), the function `rusterpret_test_getpid::getpid` of the crate `rusterpret_test_getpid`",
            Some("4242"),
        ),
    ];
    for (name, files, named, native) in &cases {
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(file, content)| (file.as_str(), content.as_str()))
            .collect();
        Assembled::refused(name, &files, named, *native);
    }
}

#[test]
fn a_native_library_that_the_toolchain_does_not_name_is_refused_and_one_it_names_answers_as_natively()
 {
    let linked = "[package]\nname = \"counted-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nrusterpret-test-linked = \"=0.1.0\"\n";
    let allowed = Counted::project(
        "native-linked",
        linked,
        "pub fn run() -> i32 {\n    rusterpret_test_linked::value()\n}\n",
        None,
    );
    let live = allowed.serve(&[], &[]);
    let reply = live.get("/");
    if Foreign::apple() {
        let named = "a native library the loader would load (`rt`), named by the crate `rusterpret_test_linked`";
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "the toolchain of macOS names no library `rt`: {}",
            reply.body
        );
        assert!(reply.body.contains(named), "{}", reply.body);
    } else {
        let native = allowed.native();
        assert_eq!(native, "7", "natively");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "the six libraries of the crate libc on Linux are named by the toolchain as well\n{}",
            live.told()
        );
    }
    drop(live);

    let page = Local::project("native-page");
    Live::put(
        &page.site.join("index.rs"),
        b"#[link(name = \"z\")]\nunsafe extern \"C\" {}\n\npub fn run() -> i32 {\n    mylib::value()\n}\n",
    );
    let library = Local::project("native-library");
    Live::put(
        &library.site.join(Local::LIBRARY),
        format!(
            "#[link(name = \"z\")]\nunsafe extern \"C\" {{}}\n\n{}",
            Local::origin(Local::LIBRARY)
        )
        .as_bytes(),
    );
    for (project, named) in [
        (
            &page,
            "a native library the loader would load (`z`), named by the page",
        ),
        (
            &library,
            "a native library the loader would load (`z`), named by the crate `mylib`",
        ),
    ] {
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (501, "unsupported"),
            "{named}: {}",
            reply.body
        );
        assert!(reply.body.contains(named), "{}", reply.body);
    }
}

#[test]
fn the_names_the_system_library_of_macos_carries_are_taken_there_and_util_is_not() {
    for (library, carried) in [("pthread", true), ("dl", true), ("util", false)] {
        let project = Local::project(&format!("native-system-{library}"));
        Live::put(
            &project.site.join("index.rs"),
            format!(
                "#[link(name = \"{library}\")]\nunsafe extern \"C\" {{}}\n\npub fn run() -> i32 {{\n    mylib::value()\n}}\n"
            )
            .as_bytes(),
        );
        let native = project.native();
        assert_eq!(native, "1", "{library}: natively the program links");
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        match carried || !Foreign::apple() {
            true => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, native.as_str()),
                "{library}\n{}",
                live.told()
            ),
            false => {
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (501, "unsupported"),
                    "{library}: {}",
                    reply.body
                );
                assert!(
                    reply.body.contains(&format!(
                        "a native library the loader would load (`{library}`), named by the page"
                    )),
                    "{library}: {}",
                    reply.body
                );
            }
        }
    }
}

#[test]
fn a_native_library_of_another_kind_or_with_a_modifier_is_refused_also_when_the_toolchain_names_it()
{
    let page = |link: &str| {
        format!(
            "#[link({link})]\nunsafe extern \"C\" {{}}\n\npub fn run() -> i32 {{\n    mylib::value()\n}}\n"
        )
    };
    for (name, link, refused) in [
        (
            "native-kind-static",
            "name = \"c\", kind = \"static\"",
            Some("a native library the loader would load (`c`, kind `static`), named by the page"),
        ),
        (
            "native-kind-whole",
            "name = \"c\", kind = \"static\", modifiers = \"+whole-archive\"",
            Some(
                "a native library the loader would load (`c`, kind `static` with `+whole-archive`), named by the page",
            ),
        ),
        (
            "native-kind-verbatim",
            "name = \"c\", modifiers = \"+verbatim\"",
            Some(
                "a native library the loader would load (`c` with `+verbatim`), named by the page",
            ),
        ),
        ("native-kind-dylib", "name = \"c\", kind = \"dylib\"", None),
        ("native-kind-plain", "name = \"c\"", None),
    ] {
        let project = Local::project(name);
        Live::put(&project.site.join("index.rs"), page(link).as_bytes());
        let live = project.serve(&[], &[]);
        let reply = live.get("/");
        match refused {
            Some(named) => {
                let target = project.directory.join("native").display().to_string();
                let output = project.cargo(&[
                    "run",
                    "--locked",
                    "--offline",
                    "-q",
                    "--target-dir",
                    &target,
                ]);
                let told = String::from_utf8_lossy(&output.stderr);
                let expected = match link.contains("static") {
                    true => "could not find native static library `c`",
                    false => "error",
                };
                let links = cfg!(target_vendor = "apple") && link.contains("+verbatim");
                match links {
                    true => assert!(
                        output.status.success(),
                        "{name}: natively the linker of macOS takes the name as it is\n{told}"
                    ),
                    false => assert!(
                        !output.status.success() && told.contains(expected),
                        "{name}: natively\n{told}"
                    ),
                }
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (501, "unsupported"),
                    "{name}: {}",
                    reply.body
                );
                assert!(reply.body.contains(named), "{name}: {}", reply.body);
            }
            None => {
                let native = project.native();
                assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, native.as_str()),
                    "{name}\n{}",
                    live.told()
                );
            }
        }
    }
    let library = Local::project("native-kind-library");
    Live::put(
        &library.site.join(Local::LIBRARY),
        format!(
            "#[link(name = \"m\", kind = \"static\")]\nunsafe extern \"C\" {{}}\n\n{}",
            Local::origin(Local::LIBRARY)
        )
        .as_bytes(),
    );
    let live = library.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("a native library the loader would load (`m`, kind `static`), named by the crate `mylib`"),
        "{}",
        reply.body
    );
}

#[test]
fn an_allocator_function_of_the_standard_library_written_by_hand_does_not_run_as_it_does_not_link_natively()
 {
    let project = Local::project("internal-allocator");
    Live::put(
        &project.site.join("index.rs"),
        b"#![feature(rustc_attrs)]\n\nuse std::alloc::GlobalAlloc;\n\nstatic mut SEEN: usize = 0;\n\n#[rustc_std_internal_symbol]\npub unsafe fn __rust_alloc(size: usize, align: usize) -> *mut u8 {\n    unsafe {\n        if size == 12345 {\n            SEEN += 1;\n        }\n        std::alloc::System.alloc(std::alloc::Layout::from_size_align_unchecked(size, align))\n    }\n}\n\npub fn run() -> i32 {\n    let made = vec![1u8; 12345];\n    (made.len() as i32) * 0 + unsafe { SEEN as i32 } + mylib::value()\n}\n",
    );
    let target = project.directory.join("native").display().to_string();
    let output = project.cargo(&[
        "run",
        "--locked",
        "--offline",
        "-q",
        "--target-dir",
        &target,
    ]);
    let told = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && told.contains("__rust_alloc"),
        "natively the program does not link, because the shim of the allocator defines the same symbol\n{told}"
    );
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("an item marked as a symbol of the standard library (`#[rustc_std_internal_symbol]`), the function `__rust_alloc` of the page"),
        "{}",
        reply.body
    );
}

#[test]
fn a_symbol_of_the_standard_library_written_by_hand_outside_a_global_allocator_is_refused() {
    let project = Local::project("internal-dealloc");
    Live::put(
        &project.site.join("index.rs"),
        b"#![feature(rustc_attrs)]\n\nuse std::alloc::GlobalAlloc;\n\n#[rustc_std_internal_symbol]\npub unsafe fn __rust_dealloc(pointer: *mut u8, size: usize, align: usize) {\n    unsafe {\n        std::alloc::System.dealloc(pointer, std::alloc::Layout::from_size_align_unchecked(size, align))\n    }\n}\n\npub fn run() -> i32 {\n    let made = vec![1u8; 10];\n    made.len() as i32 + mylib::value()\n}\n",
    );
    let target = project.directory.join("native").display().to_string();
    let output = project.cargo(&[
        "run",
        "--locked",
        "--offline",
        "-q",
        "--target-dir",
        &target,
    ]);
    let told = String::from_utf8_lossy(&output.stderr);
    match cfg!(target_vendor = "apple") {
        true => assert_eq!(
            Project::succeeded(output.clone()),
            "11",
            "natively the linker of macOS only warns of the duplicate symbol\n{told}"
        ),
        false => assert!(
            !output.status.success()
                && told.contains("duplicate symbol")
                && told.contains("__rust_dealloc"),
            "natively the program does not link\n{told}"
        ),
    }
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.header("x-rusterpret-error")),
        (501, "unsupported"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains("an item marked as a symbol of the standard library (`#[rustc_std_internal_symbol]`), the function `__rust_dealloc` of the page"),
        "{}",
        reply.body
    );
}

#[test]
fn what_is_refused_in_a_crate_is_found_again_after_a_change_and_the_check_of_a_changed_library_is_new()
 {
    let project = Local::project("checked-kept");
    let live = project.serve(&[], &[]);
    let exported = format!(
        "#[unsafe(no_mangle)]\npub extern \"C\" fn mylib_exported() {{}}\n\n{}",
        Local::origin(Local::LIBRARY)
    );
    for (round, library, refused) in [
        (0, Local::origin(Local::LIBRARY), false),
        (1, exported.clone(), true),
        (2, exported, true),
        (3, Local::origin(Local::LIBRARY), false),
    ] {
        Live::put(&project.site.join(Local::LIBRARY), library.as_bytes());
        Live::put(
            &project.site.join("index.rs"),
            format!(
                "pub fn run() -> i32 {{\n    mylib::value()\n}}\n{}",
                "\n".repeat(round)
            )
            .as_bytes(),
        );
        let reply = live.get("/");
        match refused {
            true => assert!(
                reply.status == 501
                    && reply
                        .body
                        .contains("an item exported under a fixed symbol name (`mylib_exported`)"),
                "round {round}: {} {}",
                reply.status,
                reply.body
            ),
            false => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, "1"),
                "round {round}\n{}",
                live.told()
            ),
        }
    }
    drop(live);

    let from_crates = Counted::project(
        "checked-crate",
        Assembled::TOP,
        "pub fn run() -> String {\n    rusterpret_test_getpid::id().to_string()\n}\n",
        None,
    );
    let live = from_crates.serve(&[], &[]);
    for round in 0..3 {
        Live::put(
            &from_crates.site.join("index.rs"),
            format!(
                "pub fn run() -> String {{\n    rusterpret_test_getpid::id().to_string()\n}}\n{}",
                "\n".repeat(round)
            )
            .as_bytes(),
        );
        let reply = live.get("/");
        assert!(
            reply.status == 501
                && reply
                    .body
                    .contains("an item exported under a fixed symbol name (`getpid`)"),
            "round {round}: {} {}",
            reply.status,
            reply.body
        );
    }
}

#[test]
fn a_library_that_asks_for_a_variable_its_package_sets_otherwise_gets_the_value_cargo_gives_it() {
    let project = Local::project("calls-apart");
    Live::put(
        &project.site.join(Local::LIBRARY),
        format!(
            "{}\npub fn name() -> &'static str {{\n    env!(\"CARGO_PKG_NAME\")\n}}\n",
            Local::origin(Local::LIBRARY)
        )
        .as_bytes(),
    );
    Live::put(
        &project.site.join("index.rs"),
        b"pub fn run() -> String {\n    format!(\"{} {} {}\", env!(\"CARGO_PKG_NAME\"), mylib::name(), mylib::value())\n}\n",
    );
    let native = project.native();
    assert_eq!(native, "local-page mylib 1", "natively");
    let live = project.serve(&[], &[]);
    for round in 0..2 {
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "round {round}: the library is compiled in a process of its own with its environment\n{}",
            live.told()
        );
        Live::put(
            &project.site.join("index.rs"),
            format!(
                "pub fn run() -> String {{\n    format!(\"{{}} {{}} {{}}\", env!(\"CARGO_PKG_NAME\"), mylib::name(), mylib::value())\n}}\n{}",
                "\n".repeat(round + 1)
            )
            .as_bytes(),
        );
    }
}

#[test]
fn the_folder_of_the_manifest_a_page_and_a_library_ask_for_is_the_served_folder_not_the_copy_for_cargo()
 {
    let project = Local::project("calls-manifest-folder");
    Live::put(
        &project.site.join(Local::LIBRARY),
        format!(
            "{}\npub fn folder() -> &'static str {{\n    env!(\"CARGO_MANIFEST_DIR\")\n}}\n",
            Local::origin(Local::LIBRARY)
        )
        .as_bytes(),
    );
    Live::put(
        &project.site.join("index.rs"),
        b"pub fn run() -> String {\n    format!(\"{} {}\", env!(\"CARGO_MANIFEST_DIR\"), mylib::folder())\n}\n",
    );
    let native = project.native();
    let site = project.site.display().to_string();
    assert_eq!(native, format!("{site} {site}/mylib"), "natively");
    let live = project.serve(&[], &[]);
    let reply = live.get("/");
    assert_eq!(
        (reply.status, reply.body.as_str()),
        (200, native.as_str()),
        "{}",
        live.told()
    );
}

struct Tangle {
    name: &'static str,
    files: &'static [(&'static str, &'static str)],
    changes: &'static [(&'static str, &'static str)],
    settings: &'static [(&'static str, &'static str)],
    ways: &'static [(&'static str, Option<&'static str>)],
    apple: &'static [&'static str],
}

impl Tangle {
    const PLACE: &'static str = "ABSOLUTE";

    fn laid(&self, way: &str) -> Project {
        let project = Project::lay(&format!("tangle-{}-{way}", self.name), &[]);
        for (path, content) in self.files {
            self.put(&project, path, content);
        }
        project
    }

    fn put(&self, project: &Project, path: &str, content: &str) {
        let site = project.site.display().to_string();
        Live::put(
            &project.site.join(path),
            content.replace(Self::PLACE, &site).as_bytes(),
        );
    }

    fn native(&self, twin: &Project) -> Result<String, String> {
        let target = twin.directory.join("native").display().to_string();
        let output = twin.cargo_with(
            &["run", "--offline", "-q", "--target-dir", &target],
            self.settings,
        );
        match output.status.success() {
            true => Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned()),
            false => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        }
    }

    fn agrees(&self, native: &Result<String, String>, step: usize, reply: &Reply, label: &str) {
        let expected = match (Foreign::apple(), self.apple.get(step)) {
            (true, Some(value)) => Ok(String::from(*value)),
            _ => native.clone(),
        };
        match expected {
            Ok(value) => assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, value.as_str()),
                "{label}"
            ),
            Err(said) => {
                let kind = match said.contains("panicked at") {
                    true => "runtime",
                    false => "diagnostic",
                };
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, kind),
                    "{label}\n{}\nnatively:\n{said}",
                    reply.body
                );
                let first = said
                    .lines()
                    .find(|line| line.starts_with("error") && !line.contains('/'));
                if let Some(first) = first {
                    assert!(
                        reply.body.contains(first),
                        "{label}: {first} is not in the answer\n{}",
                        reply.body
                    );
                }
            }
        }
    }

    fn answers(
        &self,
        native: &Result<String, String>,
        step: usize,
        refusal: Option<&str>,
        live: &Live,
        label: &str,
    ) {
        let reply = live.get("/");
        let label = format!("{} {label}\n{}", self.name, live.told());
        match refusal {
            Some(reason) => {
                assert!(native.is_ok(), "{label}: natively {native:?}");
                assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (501, "unsupported"),
                    "{label}\n{}",
                    reply.body
                );
                assert!(reply.body.contains(reason), "{label}\n{}", reply.body);
            }
            None => self.agrees(native, step, &reply, &label),
        }
    }

    fn locked(&self, twin: &Project, project: &Project, refusal: Option<&str>, label: &str) {
        let native = fs::read(twin.site.join("Cargo.lock")).ok();
        let served = fs::read(project.site.join("Cargo.lock")).ok();
        if refusal.is_none() {
            assert!(
                native == served,
                "{} {label}: the lockfile of the served folder is not the one cargo run wrote\nnatively:\n{}\nserved:\n{}",
                self.name,
                String::from_utf8_lossy(&native.unwrap_or_default()),
                String::from_utf8_lossy(&served.unwrap_or_default())
            );
        }
    }

    fn held(&self) {
        let twin = self.laid("native");
        let before = self.native(&twin);
        let mut served = Vec::new();
        for (way, refusal) in self.ways {
            let project = self.laid(way);
            let options: &[&str] = match *way {
                "interface" => &["--api"],
                _ => &[],
            };
            let mut settings = self.settings.to_vec();
            settings.extend(Project::TOKEN);
            let mut first = project.serve(options, &settings);
            self.answers(
                &before,
                0,
                *refusal,
                &first,
                &format!("{way}, the first start"),
            );
            self.answers(
                &before,
                0,
                *refusal,
                &first,
                &format!("{way}, the second request"),
            );
            self.locked(
                &twin,
                &project,
                *refusal,
                &format!("{way}, after the first start"),
            );
            first.stop();
            let second = project.serve(options, &settings);
            self.answers(
                &before,
                0,
                *refusal,
                &second,
                &format!("{way}, the second start"),
            );
            served.push((way, refusal, project, second, first));
        }
        for (step, (path, content)) in self.changes.iter().enumerate() {
            self.put(&twin, path, content);
            let after = self.native(&twin);
            for (way, refusal, project, live, _) in &served {
                self.put(project, path, content);
                self.answers(
                    &after,
                    step + 1,
                    **refusal,
                    live,
                    &format!("{way}, after change {}", step + 1),
                );
            }
        }
        for (way, refusal, project, live, _) in &served {
            let _ = live;
            self.locked(&twin, project, **refusal, &format!("{way}, at the end"));
        }
    }
}

#[test]
fn tangle_a_static_of_a_library_two_others_share_is_one() {
    Tangle {
        name: "01",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nb = { path = \"b\" }\nc = { path = \"c\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {} {}\", a::twice(), b::once(), c::COUNT.load(std::sync::atomic::Ordering::Relaxed))\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn twice() -> i32 {\n    c::bump();\n    c::bump()\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("b/src/lib.rs", "pub fn once() -> i32 {\n    c::bump()\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "use std::sync::atomic::{AtomicI32, Ordering};\n\npub static COUNT: AtomicI32 = AtomicI32::new(0);\n\npub const STEP: i32 = 1;\n\npub fn bump() -> i32 {\n    COUNT.fetch_add(STEP, Ordering::Relaxed) + STEP\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "use std::sync::atomic::{AtomicI32, Ordering};\n\npub static COUNT: AtomicI32 = AtomicI32::new(0);\n\npub const STEP: i32 = 10;\n\npub fn bump() -> i32 {\n    COUNT.fetch_add(STEP, Ordering::Relaxed) + STEP\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_chain_of_three_libraries_follows_its_leaf() {
    Tangle {
        name: "02",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nb = { path = \"../b\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    b::value() + 100\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    c::value() + 10\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_renamed_with_package() {
    Tangle {
        name: "03",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\nalias = { package = \"mylib\", path = \"mylib\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", alias::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("mylib/Cargo.toml", "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("mylib/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("mylib/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_one_library_under_two_names_fails_as_cargo_fails() {
    Tangle {
        name: "04",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\none = { package = \"mylib\", path = \"mylib\" }\ntwo = { package = \"mylib\", path = \"mylib\" }\n"),
            ("index.rs", "use std::any::TypeId;\n\npub fn run() -> String {\n    let same = TypeId::of::<one::Kind>() == TypeId::of::<two::Kind>();\n    format!(\"{} {} {same}\", one::value(), two::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("mylib/Cargo.toml", "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("mylib/src/lib.rs", "pub struct Kind;\n\npub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("mylib/src/lib.rs", "pub struct Kind;\n\npub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_two_versions_of_one_local_library() {
    Tangle {
        name: "05",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\nold = { package = \"ver\", path = \"v1\" }\nnew = { package = \"ver\", path = \"v2\" }\na = { path = \"a\" }\n"),
            ("index.rs", "use std::any::TypeId;\n\npub fn run() -> String {\n    let same = TypeId::of::<old::Kind>() == TypeId::of::<new::Kind>();\n    format!(\"{} {} {} {same}\", old::value(), new::value(), a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("v1/Cargo.toml", "[package]\nname = \"ver\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("v1/src/lib.rs", "pub struct Kind;\n\npub fn value() -> i32 {\n    1\n}\n"),
            ("v2/Cargo.toml", "[package]\nname = \"ver\"\nversion = \"0.2.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("v2/src/lib.rs", "pub struct Kind;\n\npub fn value() -> i32 {\n    2\n}\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nver = { path = \"../v1\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    ver::value() + 100\n}\n"),
        ],
        changes: &[
            ("v1/src/lib.rs", "pub struct Kind;\n\npub fn value() -> i32 {\n    5\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_the_features_of_a_shared_library_are_united() {
    Tangle {
        name: "06",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nb = { path = \"b\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), b::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value()\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\", features = [\"loud\"] }\n"),
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    c::value()\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[features]\nloud = []\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    if cfg!(feature = \"loud\") { 100 } else { 1 }\n}\n"),
        ],
        changes: &[
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_an_optional_library_behind_a_feature() {
    Tangle {
        name: "07",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\", features = [\"extra\"] }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\", optional = true }\n\n[features]\nextra = [\"dep:c\"]\n"),
            ("a/src/lib.rs", "#[cfg(feature = \"extra\")]\npub fn value() -> i32 {\n    c::value() + 100\n}\n\n#[cfg(not(feature = \"extra\"))]\npub fn value() -> i32 {\n    0\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_the_default_features_of_a_library_switched_off_and_on() {
    Tangle {
        name: "08",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\", default-features = false }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value()\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[features]\ndefault = [\"std\"]\nstd = []\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    if cfg!(feature = \"std\") { 100 } else { 1 }\n}\n"),
        ],
        changes: &[
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_crate_from_the_registry_with_a_crate_of_its_own() {
    Tangle {
        name: "09",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\nrusterpret-test-outer = \"0.1\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", rusterpret_test_outer::outer())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
        ],
        changes: &[
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", rusterpret_test_outer::outer() + 1)\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_type_of_a_crate_crosses_a_library_a_crate_and_the_page() {
    Tangle {
        name: "10",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.1\"\nrusterpret-test-outer = \"0.1\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", rusterpret_test_inner::read(a::made()), rusterpret_test_inner::read(rusterpret_test_outer::make(7)))\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nrusterpret-test-inner = \"0.1\"\n"),
            ("a/src/lib.rs", "pub fn made() -> rusterpret_test_inner::Token {\n    rusterpret_test_inner::Token(3)\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn made() -> rusterpret_test_inner::Token {\n    rusterpret_test_inner::Token(4)\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_two_versions_of_one_crate_from_the_registry() {
    Tangle {
        name: "11",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\nrusterpret-test-inner = \"0.2\"\nrusterpret-test-outer = \"0.1\"\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {} {}\", rusterpret_test_inner::level(), rusterpret_test_outer::outer(), a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nrusterpret-test-inner = { version = \"0.1\", features = [\"loud\"] }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    rusterpret_test_inner::level()\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    rusterpret_test_inner::level() + 5\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_named_for_another_target_is_not_built_and_not_missed() {
    Tangle {
        name: "12",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[target.'cfg(unix)'.dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \"w\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("w/Cargo.toml", "[package]\nname = \"w\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("w/src/lib.rs", "compile_error!(\"this library is for another target\");\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_with_a_dev_and_a_build_dependency_of_its_own() {
    Tangle {
        name: "13",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dev-dependencies]\nt = { path = \"../t\" }\n\n[build-dependencies]\nu = { path = \"../u\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("t/Cargo.toml", "[package]\nname = \"t\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("t/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("u/Cargo.toml", "[package]\nname = \"u\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("u/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_cycle_through_a_dev_dependency() {
    Tangle {
        name: "14",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\nb = { path = \"b\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", b::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dev-dependencies]\nb = { path = \"../b\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\na = { path = \"../a\" }\n"),
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    a::value() + 10\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_one_library_by_a_relative_and_by_an_absolute_path_is_refused_with_the_reason() {
    Tangle {
        name: "15",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nc = { path = \"ABSOLUTE/c\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), c::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value() + 10\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", Some("is named by an absolute path in one manifest and by a relative path in another")), ("interface", Some("is named by an absolute path, and while the interface for programs is on"))],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_the_lints_of_the_page_do_not_reach_a_library() {
    Tangle {
        name: "16",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n\n[lints.rust]\nunused_variables = \"deny\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    let unused = 1;\n    1\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_the_lints_of_an_inner_library_fail_it_until_it_is_repaired() {
    Tangle {
        name: "17",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nb = { path = \"../b\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    b::value()\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[lints.rust]\nunused_variables = \"deny\"\n"),
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    let unused = 1;\n    1\n}\n"),
        ],
        changes: &[
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_cfg_from_rustflags_reaches_the_page_a_library_and_a_crate() {
    Tangle {
        name: "18",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.1\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), rusterpret_test_inner::level())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    if cfg!(fast) { 100 } else { 1 }\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    if cfg!(fast) { 200 } else { 2 }\n}\n"),
        ],
        settings: &[("RUSTFLAGS", "--cfg fast")],
        ways: &[("plain", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_cfg_from_a_configuration_reaches_the_page_a_library_and_a_crate() {
    Tangle {
        name: "19",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.1\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), rusterpret_test_inner::level())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    if cfg!(fast) { 100 } else { 1 }\n}\n"),
            (".cargo/config.toml", "[build]\nrustflags = [\"--cfg\", \"fast\"]\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    if cfg!(fast) { 200 } else { 2 }\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_denied_lint_from_a_configuration_is_capped_for_a_crate_and_holds_for_a_library() {
    Tangle {
        name: "20",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.1\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), rusterpret_test_inner::level())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            (".cargo/config.toml", "[build]\nrustflags = [\"-D\", \"unused_variables\"]\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_profile_for_one_package_of_the_chain() {
    Tangle {
        name: "21",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nc = { path = \"c\" }\n\n[profile.dev.package.c]\noverflow-checks = false\ndebug-assertions = false\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {} {} {}\", cfg!(debug_assertions), a::checked(), c::checked(), c::added(i32::MAX))\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n\npub fn added(value: i32) -> i32 {\n    std::hint::black_box(value) + std::hint::black_box(1)\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n\npub fn added(value: i32) -> i32 {\n    std::hint::black_box(value) + std::hint::black_box(2)\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_profile_for_every_package_but_the_page() {
    Tangle {
        name: "22",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.1\"\n\n[profile.dev.package.\"*\"]\ndebug-assertions = false\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::checked(), rusterpret_test_inner::level())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n"),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn checked() -> bool {\n    !cfg!(debug_assertions)\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_build_script_in_the_leaf_of_a_chain_is_refused_and_named() {
    Tangle {
        name: "23",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value()\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("c/build.rs", "fn main() {}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", Some("c 0.1.0 has a build script")), ("interface", Some("a local library has a build script"))],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_destructors_of_two_libraries_write_to_a_static_of_a_third() {
    Tangle {
        name: "24",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nb = { path = \"b\" }\nc = { path = \"c\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    {\n        let _first = a::Guard(\"a\");\n        let _second = b::Guard(\"b\");\n        c::note(\"body\");\n    }\n    c::taken()\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub struct Guard(pub &'static str);\n\nimpl Drop for Guard {\n    fn drop(&mut self) {\n        c::note(self.0);\n    }\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("b/src/lib.rs", "pub struct Guard(pub &'static str);\n\nimpl Drop for Guard {\n    fn drop(&mut self) {\n        c::note(self.0);\n    }\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "use std::sync::Mutex;\n\nstatic LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());\n\npub fn note(text: &str) {\n    LOG.lock().unwrap().push(String::from(text));\n}\n\npub fn taken() -> String {\n    std::mem::take(&mut *LOG.lock().unwrap()).join(SEPARATOR)\n}\n\nconst SEPARATOR: &str = \",\";\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "use std::sync::Mutex;\n\nstatic LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());\n\npub fn note(text: &str) {\n    LOG.lock().unwrap().push(String::from(text));\n}\n\npub fn taken() -> String {\n    std::mem::take(&mut *LOG.lock().unwrap()).join(SEPARATOR)\n}\n\nconst SEPARATOR: &str = \";\";\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_trait_of_a_third_library_generic_dyn_and_by_its_type() {
    Tangle {
        name: "25",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nb = { path = \"b\" }\nc = { path = \"c\" }\n"),
            ("index.rs", "use std::any::TypeId;\n\npub fn run() -> String {\n    let boxed: Box<dyn c::Named> = a::boxed();\n    let same = a::kind() == b::kind() && a::kind() == TypeId::of::<c::Shared>();\n    format!(\"{} {} {} {same}\", b::described(&a::Own), b::through(boxed.as_ref()), b::sum::<a::Own>())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "use std::any::TypeId;\n\npub struct Own;\n\nimpl c::Named for Own {\n    fn name(&self) -> String {\n        String::from(\"own\")\n    }\n}\n\nimpl c::Weighed for Own {\n    const WEIGHT: i32 = 7;\n}\n\npub fn boxed() -> Box<dyn c::Named> {\n    Box::new(c::Shared)\n}\n\npub fn kind() -> TypeId {\n    TypeId::of::<c::Shared>()\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("b/src/lib.rs", "use std::any::TypeId;\n\npub fn described<T: c::Named>(value: &T) -> String {\n    value.name()\n}\n\npub fn through(value: &dyn c::Named) -> String {\n    value.name()\n}\n\npub fn sum<T: c::Weighed>() -> i32 {\n    T::WEIGHT + <c::Shared as c::Weighed>::WEIGHT\n}\n\npub fn kind() -> TypeId {\n    TypeId::of::<c::Shared>()\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub trait Named {\n    fn name(&self) -> String;\n}\n\npub trait Weighed {\n    const WEIGHT: i32;\n}\n\npub struct Shared;\n\nimpl Named for Shared {\n    fn name(&self) -> String {\n        String::from(\"shared\")\n    }\n}\n\nimpl Weighed for Shared {\n    const WEIGHT: i32 = 1;\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub trait Named {\n    fn name(&self) -> String;\n}\n\npub trait Weighed {\n    const WEIGHT: i32;\n}\n\npub struct Shared;\n\nimpl Named for Shared {\n    fn name(&self) -> String {\n        String::from(\"common\")\n    }\n}\n\nimpl Weighed for Shared {\n    const WEIGHT: i32 = 100;\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_whose_crate_name_and_source_differ_from_its_package() {
    Tangle {
        name: "26",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na-pkg = { path = \"a\" }\nb = { path = \"b\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", other::value(), inner_lib::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a-pkg\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\nname = \"other\"\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\nname = \"inner_lib\"\npath = \"source/entry.rs\"\n\n"),
            ("b/source/entry.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        changes: &[
            ("b/source/entry.rs", "pub fn value() -> i32 {\n    3\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_inside_the_folder_of_another() {
    Tangle {
        name: "27",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nb = { path = \"nested/b\" }\n"),
            ("a/src/lib.rs", "pub use b::value;\n"),
            ("a/nested/b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/nested/b/src/lib.rs", "mod part;\n\npub fn value() -> i32 {\n    part::VALUE\n}\n"),
            ("a/nested/b/src/part.rs", "pub const VALUE: i32 = 1;\n"),
        ],
        changes: &[
            ("a/nested/b/src/part.rs", "pub const VALUE: i32 = 2;\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_the_layout_of_a_type_of_the_leaf_changes_and_changes_back() {
    Tangle {
        name: "28",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nc = { path = \"c\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    let point = a::made();\n    format!(\"{} {} {}\", c::sum(&point), std::mem::size_of::<c::Point>(), a::listed().len())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn made() -> c::Point {\n    c::Point::new(3)\n}\n\npub fn listed() -> Vec<c::Point> {\n    vec![c::Point::new(1), c::Point::new(2)]\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub struct Point {\n    x: i32,\n}\n\nimpl Point {\n    pub fn new(x: i32) -> Point {\n        Point { x }\n    }\n}\n\npub fn sum(point: &Point) -> i64 {\n    i64::from(point.x)\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub struct Point {\n    x: i32,\n    y: i64,\n    z: [u8; 3],\n}\n\nimpl Point {\n    pub fn new(x: i32) -> Point {\n        Point { x, y: 1000, z: [1, 2, 3] }\n    }\n}\n\npub fn sum(point: &Point) -> i64 {\n    i64::from(point.x) + point.y + i64::from(point.z[2])\n}\n"),
            ("c/src/lib.rs", "pub struct Point {\n    x: i32,\n}\n\nimpl Point {\n    pub fn new(x: i32) -> Point {\n        Point { x }\n    }\n}\n\npub fn sum(point: &Point) -> i64 {\n    i64::from(point.x)\n}\n"),
            ("c/src/lib.rs", "pub struct Point {\n    x: i32,\n    y: i64,\n    z: [u8; 3],\n}\n\nimpl Point {\n    pub fn new(x: i32) -> Point {\n        Point { x, y: 1000, z: [1, 2, 3] }\n    }\n}\n\npub fn sum(point: &Point) -> i64 {\n    i64::from(point.x) + point.y + i64::from(point.z[2])\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_one_name_for_two_libraries_in_two_crates() {
    Tangle {
        name: "29",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\nx = { package = \"first\", path = \"first\" }\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", x::value(), a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nx = { package = \"second\", path = \"../second\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    x::value() + 100\n}\n"),
            ("first/Cargo.toml", "[package]\nname = \"first\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("first/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("second/Cargo.toml", "[package]\nname = \"second\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("second/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
        ],
        changes: &[
            ("second/src/lib.rs", "pub fn value() -> i32 {\n    3\n}\n"),
            ("first/src/lib.rs", "pub fn value() -> i32 {\n    4\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_modules_of_the_same_name_in_two_libraries() {
    Tangle {
        name: "30",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nb = { path = \"b\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), b::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "mod util;\n\npub fn value() -> i32 {\n    util::VALUE\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("b/src/lib.rs", "mod util;\n\npub fn value() -> i32 {\n    util::VALUE\n}\n"),
            ("a/src/util.rs", "pub const VALUE: i32 = 1;\n"),
            ("b/src/util.rs", "pub const VALUE: i32 = 2;\n"),
        ],
        changes: &[
            ("b/src/util.rs", "pub const VALUE: i32 = 20;\n"),
            ("a/src/util.rs", "pub const VALUE: i32 = 10;\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_begins_to_use_another_and_stops_and_the_lockfile_follows() {
    Tangle {
        name: "31",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    7\n}\n"),
        ],
        changes: &[
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value() + 1\n}\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    8\n}\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_const_behind_a_generic_function_of_the_leaf() {
    Tangle {
        name: "32",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nb = { path = \"../b\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    b::value() + 100\n}\n"),
            ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    c::value::<i32>() + 10\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub const BASE: i32 = 1;\n\n#[inline]\npub fn value<T: From<i32>>() -> T {\n    T::from(BASE)\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub const BASE: i32 = 2;\n\n#[inline]\npub fn value<T: From<i32>>() -> T {\n    T::from(BASE)\n}\n"),
            ("b/src/lib.rs", "pub fn value() -> i32 {\n    c::value::<i32>() + 20\n}\n"),
            ("c/src/lib.rs", "pub const BASE: i32 = 1;\n\n#[inline]\npub fn value<T: From<i32>>() -> T {\n    T::from(BASE)\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_feature_of_a_crate_switched_on_by_a_library_and_another_version_for_the_page() {
    Tangle {
        name: "33",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.1\"\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), rusterpret_test_inner::level())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nrusterpret-test-inner = \"0.1\"\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    rusterpret_test_inner::level() + 100\n}\n"),
        ],
        changes: &[
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nrusterpret-test-inner = { version = \"0.1\", features = [\"loud\"] }\n"),
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-inner = \"0.2\"\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_the_version_and_the_edition_of_the_leaf_change() {
    Tangle {
        name: "34",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value()\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.3.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.3.0\"\nedition = \"2018\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    let async = 2;\n    async\n}\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_an_optional_library_whose_feature_is_off_and_then_on() {
    Tangle {
        name: "35",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nc = { path = \"../c\", optional = true }\n\n[features]\nextra = [\"dep:c\"]\n"),
            ("a/src/lib.rs", "#[cfg(feature = \"extra\")]\npub fn value() -> i32 {\n    c::value() + 100\n}\n\n#[cfg(not(feature = \"extra\"))]\npub fn value() -> i32 {\n    0\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("c/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\", features = [\"extra\"] }\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_a_library_for_macos_with_a_library_of_its_own_and_one_for_linux() {
    Tangle {
        name: "36",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[target.'cfg(target_os = \"macos\")'.dependencies]\nm = { path = \"m\" }\n\n[target.'cfg(target_os = \"linux\")'.dependencies]\nl = { path = \"l\" }\n"),
            ("index.rs", "#[cfg(target_os = \"macos\")]\npub fn run() -> String {\n    format!(\"mac {}\", m::value())\n}\n\n#[cfg(target_os = \"linux\")]\npub fn run() -> String {\n    format!(\"linux {}\", l::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("m/Cargo.toml", "[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\ndeep = { path = \"../deep\" }\n"),
            ("m/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("l/Cargo.toml", "[package]\nname = \"l\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("l/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
            ("deep/Cargo.toml", "[package]\nname = \"deep\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("deep/src/lib.rs", "pub fn value() -> i32 {\n    3\n}\n"),
        ],
        changes: &[
            ("l/src/lib.rs", "pub fn value() -> i32 {\n    20\n}\n"),
            ("m/src/lib.rs", "pub fn value() -> i32 {\n    10\n}\n"),
            ("m/Cargo.toml", "[package]\nname = \"m\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &["mac 1", "mac 1", "mac 10", "mac 10"],
    }
    .held();
}

#[test]
fn tangle_a_crate_from_the_registry_comes_into_a_library_and_goes_and_the_lockfile_follows() {
    Tangle {
        name: "37",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n\n[dependencies]\na = { path = \"a\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n"),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", page::run());\n}\n"),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
        ],
        changes: &[
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n\n[dependencies]\nrusterpret-test-outer = \"0.1\"\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    rusterpret_test_outer::outer()\n}\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    1\n}\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

impl Tangle {
    const PAGE: &'static str = "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n";
    const MAIN: &'static str = "fn main() {\n    println!(\"{}\", page::run());\n}\n";
    const VALUE: &'static str = "pub fn value() -> i32 {\n    1\n}\n";
    const ASKING: &'static str = "pub fn run() -> String {\n    format!(\"{}\", a::value())\n}\n";
    const SPARE: &'static str = "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"a\"\nversion = \"0.1.0\"\ndependencies = [\n \"c\",\n]\n\n[[package]]\nname = \"c\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"page\"\nversion = \"0.1.0\"\ndependencies = [\n \"a\",\n]\n";

    fn library(name: &str) -> String {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n"
        )
    }

    fn project(name: &str, dependencies: &str, lock: Option<&str>) -> Project {
        let (a, c, w) = (Self::library("a"), Self::library("c"), Self::library("w"));
        let manifest = format!("{}{dependencies}", Self::PAGE);
        let mut files = vec![
            ("Cargo.toml", manifest.as_str()),
            ("index.rs", Self::ASKING),
            ("src/main.rs", Self::MAIN),
            (
                "rust-toolchain.toml",
                "[toolchain]\nchannel = \"nightly-2026-11-14\"\n",
            ),
            ("a/Cargo.toml", a.as_str()),
            ("a/src/lib.rs", Self::VALUE),
            ("c/Cargo.toml", c.as_str()),
            ("c/src/lib.rs", Self::VALUE),
            ("w/Cargo.toml", w.as_str()),
            ("w/src/lib.rs", Self::VALUE),
        ];
        if let Some(lock) = lock {
            files.push(("Cargo.lock", lock));
        }
        Project::lay(name, &files)
    }
}

#[test]
fn a_lockfile_that_names_a_package_for_another_target_is_not_written_anew() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dependencies = "\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \"w\" }\n";
    let registry = "\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nrusterpret-test-outer = \"0.1\"\n";
    for (way, options, mode, dependencies, named) in [
        ("plain", &[][..], 0o644, dependencies, "name = \"w\""),
        (
            "interface",
            &["--api"][..],
            0o644,
            dependencies,
            "name = \"w\"",
        ),
        ("shut", &[][..], 0o444, dependencies, "name = \"w\""),
        (
            "crate",
            &[][..],
            0o644,
            registry,
            "name = \"rusterpret-test-inner\"",
        ),
        (
            "crate-interface",
            &["--api"][..],
            0o644,
            registry,
            "name = \"rusterpret-test-inner\"",
        ),
        (
            "crate-shut",
            &[][..],
            0o444,
            registry,
            "name = \"rusterpret-test-inner\"",
        ),
    ] {
        let project = Tangle::project(&format!("tangle-lock-kept-{way}"), dependencies, None);
        project.locked();
        let lock = project.site.join("Cargo.lock");
        fs::set_permissions(&lock, fs::Permissions::from_mode(mode)).expect("the mode");
        let before = fs::read_to_string(&lock).expect("the lockfile cargo wrote");
        assert!(before.contains(named), "{before}");
        let entry = fs::metadata(&lock).expect("the lockfile");
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, project.native().as_str()),
            "{way}\n{}",
            live.told()
        );
        let after = fs::metadata(&lock).expect("the lockfile");
        assert_eq!(
            (after.ino(), after.mtime(), after.mtime_nsec()),
            (entry.ino(), entry.mtime(), entry.mtime_nsec()),
            "{way}: the lockfile was written though cargo run leaves it as it is"
        );
        assert_eq!(fs::read_to_string(&lock).expect("the lockfile"), before);
        assert!(!live.told().contains("anew"), "{way}\n{}", live.told());
    }
}

#[test]
fn a_lockfile_with_a_package_no_longer_needed_that_may_not_be_written_fails_as_cargo_run_and_is_written_once_it_may()
 {
    use std::os::unix::fs::PermissionsExt;
    let dependencies = "\n[dependencies]\na = { path = \"a\" }\n";
    let twin = Tangle::project("tangle-lock-shut-native", dependencies, Some(Tangle::SPARE));
    let shut = |project: &Project, mode: u32| {
        fs::set_permissions(
            project.site.join("Cargo.lock"),
            fs::Permissions::from_mode(mode),
        )
        .expect("the mode of the lockfile");
    };
    shut(&twin, 0o444);
    let target = twin.directory.join("native").display().to_string();
    let run = ["run", "--offline", "-q", "--target-dir", target.as_str()];
    let native = twin.cargo(&run);
    let said = String::from_utf8_lossy(&native.stderr).into_owned();
    assert!(
        !native.status.success()
            && said.contains("failed to write")
            && said.contains("Permission denied"),
        "natively cargo run fails at the lockfile it may not write: {said}"
    );
    shut(&twin, 0o644);
    let mended = Project::succeeded(twin.cargo(&run));
    let written = fs::read(twin.site.join("Cargo.lock")).expect("the lockfile cargo run wrote");
    assert!(written != Tangle::SPARE.as_bytes());
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        let project = Tangle::project(
            &format!("tangle-lock-shut-{way}"),
            dependencies,
            Some(Tangle::SPARE),
        );
        shut(&project, 0o444);
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.header("x-rusterpret-error")),
            (500, "diagnostic"),
            "{way}: {}\n{}",
            reply.body,
            live.told()
        );
        assert!(
            reply.body.contains("may not be written") && reply.body.contains("Permission denied"),
            "{way}: {}",
            reply.body
        );
        assert_eq!(
            fs::read(project.site.join("Cargo.lock")).expect("the lockfile"),
            Tangle::SPARE.as_bytes(),
            "{way}: a lockfile that may not be written was changed"
        );
        shut(&project, 0o644);
        let again = live.get("/");
        assert_eq!(
            (again.status, again.body.as_str()),
            (200, mended.as_str()),
            "{way}\n{}",
            live.told()
        );
        assert!(
            fs::read(project.site.join("Cargo.lock")).expect("the lockfile") == written,
            "{way}: the lockfile is not the one cargo run wrote"
        );
    }
}

#[test]
fn a_library_named_for_another_target_passes_the_checks_of_one_that_is_built() {
    use std::os::unix::fs::symlink;
    let forms = [
        ("sound", "w"),
        ("dot", ".w"),
        ("link", "w"),
        ("link-out", "w"),
        ("outside", "../w"),
        ("pipe", "w"),
        ("large", "w"),
        ("absolute", "ABSOLUTE/w"),
        ("workspace", "w"),
        ("dot-pipe", ".w"),
        ("link-to-dot", "w"),
        ("dot-link-nowhere", ".w"),
    ];
    let mut seen = Vec::new();
    for (case, path) in forms {
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let mut answers = Vec::new();
            for (kind, table) in [
                ("built", ""),
                ("unbuilt", "\n[target.'cfg(windows)'.dependencies]"),
            ] {
                let project = Tangle::project(
                    &format!("tangle-checks-{case}-{way}-{kind}"),
                    "\n[dependencies]\na = { path = \"a\" }\n",
                    None,
                );
                let site = project.site.display().to_string();
                let manifest = format!(
                    "{}\n[dependencies]\na = {{ path = \"a\" }}\n{table}\nw = {{ path = \"{}\" }}\n",
                    Tangle::PAGE,
                    path.replace("ABSOLUTE", &site)
                );
                Live::put(&project.site.join("Cargo.toml"), manifest.as_bytes());
                let within = project.site.join("w");
                match case {
                    "dot" => fs::rename(&within, project.site.join(".w")).expect("the dot name"),
                    "link" => {
                        fs::rename(&within, project.site.join("v")).expect("the library moved");
                        symlink("v", &within).expect("a link inside");
                    }
                    "link-out" => {
                        let outside = project.directory.join("outside");
                        fs::rename(&within, &outside).expect("the library moved out");
                        symlink(&outside, &within).expect("a link to the outside");
                    }
                    "outside" => {
                        fs::rename(&within, project.directory.join("w")).expect("moved out")
                    }
                    "pipe" => {
                        fs::remove_file(within.join("Cargo.toml")).expect("the manifest removed");
                        Orphan::pipe(&within.join("Cargo.toml"));
                    }
                    "large" => {
                        let mut text = Tangle::library("w");
                        text.push_str(
                            &"# padding of a manifest that is too large\n".repeat(420_000),
                        );
                        fs::write(within.join("Cargo.toml"), text).expect("the large manifest");
                    }
                    "dot-pipe" => {
                        fs::rename(&within, project.site.join(".w")).expect("the dot name");
                        fs::remove_file(project.site.join(".w/Cargo.toml")).expect("removed");
                        Orphan::pipe(&project.site.join(".w/Cargo.toml"));
                    }
                    "link-to-dot" => {
                        fs::rename(&within, project.site.join(".v")).expect("the dot name");
                        symlink(".v", &within).expect("a link to the dot name");
                    }
                    "dot-link-nowhere" => {
                        fs::remove_dir_all(&within).expect("the library removed");
                        symlink("nowhere", project.site.join(".w")).expect("a link to nothing");
                    }
                    "workspace" => {
                        let text = format!("{}\n[workspace]\n", Tangle::library("w"));
                        fs::write(within.join("Cargo.toml"), text).expect("a workspace");
                    }
                    _ => {}
                }
                let live = project.serve(options, &Project::TOKEN);
                let began = Instant::now();
                let reply = live.get("/");
                assert!(
                    began.elapsed() < Duration::from_secs(20),
                    "{case} {way} {kind}: the answer took {:?}",
                    began.elapsed()
                );
                let first = reply
                    .body
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .nth(1)
                    .unwrap_or_default()
                    .replace(&site, "<site>")
                    .replace(&format!("-{kind}"), "");
                answers.push((reply.status, first));
            }
            seen.push(format!("{case} {way}: {:?}", answers[0]));
            assert_eq!(
                answers[0],
                answers[1],
                "{case} {way}: a library that is built and one for another target are checked alike\n{}",
                seen.join("\n")
            );
        }
    }
    let seen = seen.join("\n");
    for (case, status) in [
        ("sound plain", 200),
        ("sound interface", 200),
        ("dot plain", 200),
        ("dot interface", 501),
        ("link plain", 501),
        ("link-out interface", 501),
        ("outside plain", 501),
        ("pipe interface", 501),
        ("large plain", 200),
        ("workspace plain", 200),
        ("absolute plain", 200),
        ("absolute interface", 501),
        ("dot-pipe interface", 501),
        ("link-to-dot interface", 501),
        ("dot-link-nowhere interface", 501),
    ] {
        assert!(
            seen.contains(&format!("{case}: ({status},")),
            "{case} is expected to answer {status}\n{seen}"
        );
    }
    assert!(
        seen.contains(
            "dot-pipe interface: (501, \"a local library lies below a name that starts with a dot"
        ),
        "{seen}"
    );
    for reason in [
        "lies below a name that starts with a dot",
        "reached through a link",
        "leads outside the served folder",
        "is not a regular file",
        "is named by an absolute path",
    ] {
        assert!(seen.contains(reason), "{reason}\n{seen}");
    }
}

#[test]
fn tangle_a_crate_named_for_another_target_with_a_crate_of_its_own_leaves_the_lockfile_when_it_goes()
 {
    Tangle {
        name: "38",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nrusterpret-test-outer = \"0.1\"\n"),
            ("index.rs", Tangle::ASKING),
            ("src/main.rs", Tangle::MAIN),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n"),
            ("a/src/lib.rs", Tangle::VALUE),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    2\n}\n"),
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\na = { path = \"a\" }\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_an_edge_between_two_libraries_the_page_keeps_using_leaves_the_lockfile() {
    Tangle {
        name: "39",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\na = { path = \"a\" }\nc = { path = \"c\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), c::value())\n}\n"),
            ("src/main.rs", Tangle::MAIN),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\nc = { path = \"../c\" }\n"),
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    c::value() + 10\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n"),
            ("c/src/lib.rs", Tangle::VALUE),
        ],
        changes: &[
            ("a/src/lib.rs", "pub fn value() -> i32 {\n    10\n}\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n"),
        ],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn tangle_an_optional_edge_named_for_a_target_leaves_the_lockfile_with_its_feature() {
    Tangle {
        name: "40",
        files: &[
            ("Cargo.toml", "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\na = { path = \"a\", features = [\"extra\"] }\nc = { path = \"c\" }\n"),
            ("index.rs", "pub fn run() -> String {\n    format!(\"{} {}\", a::value(), c::value())\n}\n"),
            ("src/main.rs", Tangle::MAIN),
            ("rust-toolchain.toml", "[toolchain]\nchannel = \"nightly-2026-11-14\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[target.'cfg(unix)'.dependencies]\nc = { path = \"../c\", optional = true }\n\n[features]\nextra = [\"dep:c\"]\n"),
            ("a/src/lib.rs", "#[cfg(feature = \"extra\")]\npub fn value() -> i32 {\n    c::value() + 10\n}\n\n#[cfg(not(feature = \"extra\"))]\npub fn value() -> i32 {\n    0\n}\n"),
            ("c/Cargo.toml", "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n"),
            ("c/src/lib.rs", Tangle::VALUE),
        ],
        changes: &[(
            "Cargo.toml",
            "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\na = { path = \"a\" }\nc = { path = \"c\" }\n",
        )],
        settings: &[],
        ways: &[("plain", None), ("interface", None)],
        apple: &[],
    }
    .held();
}

#[test]
fn a_build_script_of_a_library_for_another_target_runs_nowhere_and_the_page_answers_as_cargo_run() {
    let dependencies = "\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \"w\" }\n";
    let script = "fn main() {\n    if let Some(mark) = std::env::var_os(\"RUSTERPRET_TEST_MARK\") {\n        std::fs::write(mark, \"the build script of w ran\").unwrap();\n    }\n}\n";
    for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
        let project = Tangle::project(&format!("tangle-unbuilt-script-{way}"), dependencies, None);
        Live::put(&project.site.join("w/build.rs"), script.as_bytes());
        project.locked();
        let native = project.native();
        assert_eq!(
            fs::read_to_string(&project.mark).ok(),
            None,
            "natively the build script of a library for another target does not run"
        );
        let live = project.serve(options, &Project::TOKEN);
        let reply = live.get("/");
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, native.as_str()),
            "{way}\n{}",
            live.told()
        );
        assert_eq!(
            fs::read_to_string(&project.mark).ok(),
            None,
            "{way}: the build script ran\n{}",
            live.told()
        );
    }
}

#[test]
fn a_lockfile_with_an_entry_too_many_in_any_spelling_ends_as_cargo_run_leaves_it() {
    let dependencies = "\n[dependencies]\na = { path = \"a\" }\n";
    for (case, added) in [
        (
            "other-version",
            "\n[[package]]\nname = \"a\"\nversion = \"0.2.0\"\n",
        ),
        (
            "version-first",
            "\n[[package]]\nversion = \"9.9.9\"\nname = \"zzz\"\n",
        ),
        (
            "indented",
            "\n[[package]]\n  name = \"zzz\"\n  version = \"9.9.9\"\n",
        ),
    ] {
        let twin = Tangle::project(
            &format!("tangle-lock-entry-{case}-native"),
            dependencies,
            None,
        );
        twin.locked();
        let fitting = fs::read_to_string(twin.site.join("Cargo.lock")).expect("the lockfile");
        let given = format!("{fitting}{added}");
        fs::write(twin.site.join("Cargo.lock"), &given).expect("the lockfile with the entry");
        let target = twin.directory.join("native").display().to_string();
        let native = twin.cargo(&["run", "--offline", "-q", "--target-dir", &target]);
        let left = fs::read_to_string(twin.site.join("Cargo.lock")).expect("the lockfile");
        for (way, options) in [("plain", &[][..]), ("interface", &["--api"][..])] {
            let project = Tangle::project(
                &format!("tangle-lock-entry-{case}-{way}"),
                dependencies,
                Some(&given),
            );
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            let label = format!("{case} {way}\n{}\n{}", reply.body, live.told());
            match native.status.success() {
                true => assert_eq!(
                    (reply.status, reply.body.as_str()),
                    (200, String::from_utf8_lossy(&native.stdout).trim()),
                    "{label}"
                ),
                false => assert_eq!(
                    (reply.status, reply.header("x-rusterpret-error")),
                    (500, "diagnostic"),
                    "{label}\nnatively:\n{}",
                    String::from_utf8_lossy(&native.stderr)
                ),
            }
            let served = fs::read_to_string(project.site.join("Cargo.lock")).expect("the lockfile");
            assert!(
                served == left,
                "{case} {way}: the lockfile is not the one cargo run left\nnatively:\n{left}\nserved:\n{served}\n{}",
                live.told()
            );
            assert_eq!(
                left == given,
                served == given,
                "{case} {way}: written where cargo run does not write, or the other way round"
            );
        }
        println!(
            "{case}: natively {} and the lockfile {}",
            native.status,
            if left == given {
                "is left"
            } else {
                "is written anew"
            }
        );
    }
}

struct Probe21;

impl Probe21 {
    const DEPENDENCIES: &'static str = "\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \"w\" }\n";
    const HIDDEN: &'static str = "\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \".w\" }\n";
    const WAYS: [(&'static str, &'static [&'static str]); 2] =
        [("plain", &[]), ("interface", &["--api"])];

    fn native(twin: &Project) -> (bool, String, String) {
        let target = twin.directory.join("native").display().to_string();
        let output = twin.cargo(&["run", "--offline", "-q", "--target-dir", target.as_str()]);
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).trim().to_owned(),
            Self::short(&String::from_utf8_lossy(&output.stderr), 260),
        )
    }

    fn short(text: &str, most: usize) -> String {
        text.chars().take(most).collect::<String>().replace('\n', " | ")
    }

    fn lock(project: &Project) -> Option<String> {
        fs::read_to_string(project.site.join("Cargo.lock")).ok()
    }

    fn left(project: &Project) -> Vec<String> {
        fs::read_dir(&project.site)
            .expect("the served folder")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".Cargo") || name.contains("rusterpret-"))
            .collect()
    }

    fn dependencies(case: &str) -> &'static str {
        match case {
            "dot-folder" => Self::HIDDEN,
            _ => Self::DEPENDENCIES,
        }
    }

    fn dress(project: &Project, case: &str) {
        let w = project.site.join("w");
        let base = Tangle::library("w");
        let ran = project.directory.join("ran");
        let script = format!(
            "fn main() {{\n    std::fs::write({:?}, \"ran\").unwrap();\n}}\n",
            ran.display().to_string()
        );
        let manifest = |content: String| Live::put(&w.join("Cargo.toml"), content.as_bytes());
        match case {
            "control" => {}
            "build-script" => Live::put(&w.join("build.rs"), script.as_bytes()),
            "build-script-named" => {
                manifest(format!("{base}build = \"make.rs\"\n"));
                Live::put(&w.join("make.rs"), script.as_bytes());
            }
            "links" => {
                manifest(format!("{base}links = \"z\"\nbuild = \"build.rs\"\n"));
                Live::put(&w.join("build.rs"), script.as_bytes());
            }
            "proc-macro" => manifest(format!("{base}\n[lib]\nproc-macro = true\n")),
            "patch" => manifest(format!(
                "{base}\n[patch.crates-io]\nrusterpret-test-inner = {{ path = \"../c\" }}\n"
            )),
            "replace" => manifest(format!(
                "{base}\n[replace]\n\"rusterpret-test-inner:0.1.0\" = {{ path = \"../c\" }}\n"
            )),
            "workspace" => manifest(format!("{base}\n[workspace]\n")),
            "workspace-members" => manifest(format!("{base}\n[workspace]\nmembers = [\"../c\"]\n")),
            "large" => manifest(format!("{base}#{}\n", "x".repeat(17 * 1024 * 1024))),
            "garbage" => manifest(String::from("not toml [[[\n")),
            "missing" => fs::remove_file(w.join("Cargo.toml")).expect("the manifest removed"),
            "other-name" => manifest(Tangle::library("v")),
            "outside-dependency" => {
                manifest(format!("{base}\n[dependencies]\no = {{ path = \"../../outside\" }}\n"));
                Live::put(
                    &project.directory.join("outside/Cargo.toml"),
                    Tangle::library("o").as_bytes(),
                );
                Live::put(
                    &project.directory.join("outside/src/lib.rs"),
                    Tangle::VALUE.as_bytes(),
                );
            }
            "inner-dependency" => {
                manifest(format!("{base}\n[dependencies]\nc = {{ path = \"../c\" }}\n"))
            }
            "registry-dependency" => manifest(format!(
                "{base}\n[dependencies]\nrusterpret-test-outer = \"0.1\"\n"
            )),
            "lints" => manifest(format!("{base}\n[lints.rust]\nunsafe_code = \"forbid\"\n")),
            "cargo-features" => manifest(format!("cargo-features = [\"nothing-such\"]\n{base}")),
            "edition-unknown" => manifest(base.replace("2024", "2099")),
            "dot-folder" => fs::rename(&w, project.site.join(".w")).expect("the library moved"),
            other => panic!("no case {other}"),
        }
    }

    fn base(name: &str) -> Project {
        let dependencies = "\n[dependencies]\na = { path = \"a\" }\nrusterpret-test-outer = \"0.1\"\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \"w\" }\n";
        let project = Tangle::project(name, dependencies, None);
        Live::put(
            &project.site.join("a/Cargo.toml"),
            format!("{}\n[dependencies]\nc = {{ path = \"../c\" }}\n", Tangle::library("a")).as_bytes(),
        );
        project.locked();
        project
    }

    fn changed(case: &str, lock: &str) -> String {
        let inner = lock
            .split("name = \"rusterpret-test-inner\"\nversion = \"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or("0.1.0")
            .to_owned();
        let blocks = || -> (String, Vec<String>) {
            let mut parts = lock.split("\n[[package]]\n");
            let head = parts.next().unwrap_or("").to_owned();
            (head, parts.map(str::to_owned).collect())
        };
        match case {
            "same" => lock.to_owned(),
            "version-3" => lock.replace("version = 4\n", "version = 3\n"),
            "version-2" => lock.replace("version = 4\n", "version = 2\n"),
            "no-version" => lock.replace("version = 4\n", ""),
            "no-head" => lock
                .lines()
                .filter(|line| !line.starts_with('#'))
                .map(|line| format!("{line}\n"))
                .collect(),
            "reversed" => {
                let (head, mut parts) = blocks();
                parts.reverse();
                let parts: Vec<String> = parts
                    .iter()
                    .map(|part| part.trim_end().to_owned())
                    .collect();
                format!("{head}\n[[package]]\n{}\n", parts.join("\n\n[[package]]\n"))
            }
            "comment" => format!("{lock}# a line of the user\n"),
            "crlf" => lock.replace('\n', "\r\n"),
            "unused-local" => format!("{lock}\n[[package]]\nname = \"zzz\"\nversion = \"9.9.9\"\n"),
            "unused-local-other-version" => {
                format!("{lock}\n[[package]]\nname = \"a\"\nversion = \"0.2.0\"\n")
            }
            "unused-local-named-as-a-crate" => format!(
                "{lock}\n[[package]]\nname = \"rusterpret-test-inner\"\nversion = \"{inner}\"\n"
            ),
            "unused-local-named-as-a-crate-other-version" => format!(
                "{lock}\n[[package]]\nname = \"rusterpret-test-inner\"\nversion = \"7.7.7\"\n"
            ),
            "unused-crate" => format!(
                "{lock}\n[[package]]\nname = \"ghost\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{}\"\n",
                "0".repeat(64)
            ),
            "unused-local-version-first" => {
                format!("{lock}\n[[package]]\nversion = \"9.9.9\"\nname = \"zzz\"\n")
            }
            "unused-local-indented" => {
                format!("{lock}\n[[package]]\n  name = \"zzz\"\n  version = \"9.9.9\"\n")
            }
            "unused-local-source-indented" => format!(
                "{lock}\n[[package]]\nname = \"ghost\"\nversion = \"1.0.0\"\n  source = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
            ),
            "unused-local-inline" => {
                format!("{lock}\n[[package]] # here\nname = \"zzz\"\nversion = \"9.9.9\"\n")
            }
            "unused-local-table-array" => {
                format!("{lock}\npackage = [{{ name = \"zzz\", version = \"9.9.9\" }}]\n")
                    .replace("[[package]]", "[[other]]")
            }
            "unused-local-single-quotes" => {
                format!("{lock}\n[[package]]\nname = 'a'\nversion = '0.1.0'\ndependencies = [\n 'c',\n]\n")
            }
            "without-w" => {
                let (head, parts) = blocks();
                let kept: Vec<String> = parts
                    .into_iter()
                    .filter(|part| !part.starts_with("name = \"w\""))
                    .map(|part| part.trim_end().to_owned())
                    .collect();
                format!("{head}\n[[package]]\n{}\n", kept.join("\n\n[[package]]\n"))
            }
            "w-with-an-edge" => lock.replace(
                "name = \"w\"\nversion = \"0.1.0\"\n",
                "name = \"w\"\nversion = \"0.1.0\"\ndependencies = [\n \"c\",\n]\n",
            ),
            "page-other-version" => lock.replace(
                "name = \"page\"\nversion = \"0.1.0\"\n",
                "name = \"page\"\nversion = \"0.0.9\"\n",
            ),
            "empty" => String::new(),
            "metadata-table" => format!("{lock}\n[metadata]\nnote = \"kept\"\n"),
            other => panic!("no case {other}"),
        }
    }
}

#[test]
fn probe_a_a_library_that_is_not_built_in_many_forms() {
    let mut differing = Vec::new();
    for case in [
        "control",
        "build-script",
        "build-script-named",
        "links",
        "proc-macro",
        "patch",
        "replace",
        "workspace",
        "workspace-members",
        "large",
        "garbage",
        "missing",
        "other-name",
        "outside-dependency",
        "inner-dependency",
        "registry-dependency",
        "lints",
        "cargo-features",
        "edition-unknown",
        "dot-folder",
    ] {
        let dependencies = Probe21::dependencies(case);
        let twin = Tangle::project(&format!("probe21-a-{case}-native"), dependencies, None);
        Probe21::dress(&twin, case);
        let native = Probe21::native(&twin);
        let locked = Probe21::lock(&twin);
        println!(
            "PROBE a {case} natively: {} {:?} {:?}; build script ran {}",
            native.0,
            native.1,
            native.2,
            twin.directory.join("ran").exists()
        );
        for (way, options) in Probe21::WAYS {
            let project = Tangle::project(&format!("probe21-a-{case}-{way}"), dependencies, None);
            Probe21::dress(&project, case);
            let started = Instant::now();
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            let again = live.get("/");
            let ran = project.directory.join("ran").exists();
            let fits = match native.0 {
                true => (reply.status == 200 && reply.body == native.1) || reply.status == 501,
                false => reply.status != 200,
            };
            let verdict = match (fits, ran) {
                (_, true) => "NATIVE CODE RAN",
                (true, false) => "agree or refused",
                (false, false) => "DIFFER",
            };
            if verdict != "agree or refused" {
                differing.push(format!("{case} {way}"));
            }
            println!(
                "PROBE a {case} {way}: served {} [{}] {:?}; again {}; lockfile as natively {}; left {:?}; {} ms; {verdict}",
                reply.status,
                reply.header("x-rusterpret-error"),
                Probe21::short(&reply.body, 420),
                again.status,
                Probe21::lock(&project) == locked,
                Probe21::left(&project),
                started.elapsed().as_millis()
            );
            if live.told().contains("panicked") {
                println!("PROBE a {case} {way}: THE SERVER PANICKED\n{}", live.told());
                differing.push(format!("{case} {way} panicked"));
            }
        }
    }
    println!("PROBE a differing: {differing:?}");
}

#[test]
fn probe_b_lockfiles_cargo_run_would_or_would_not_write_anew() {
    let mut differing = Vec::new();
    for case in [
        "same",
        "version-3",
        "version-2",
        "no-version",
        "no-head",
        "reversed",
        "comment",
        "crlf",
        "unused-local",
        "unused-local-other-version",
        "unused-local-named-as-a-crate",
        "unused-local-named-as-a-crate-other-version",
        "unused-crate",
        "unused-local-version-first",
        "unused-local-indented",
        "unused-local-source-indented",
        "unused-local-inline",
        "unused-local-table-array",
        "unused-local-single-quotes",
        "without-w",
        "w-with-an-edge",
        "page-other-version",
        "empty",
        "metadata-table",
    ] {
        let twin = Probe21::base(&format!("probe21-b-{case}-native"));
        let given = Probe21::changed(case, &Probe21::lock(&twin).expect("the lockfile"));
        Live::put(&twin.site.join("Cargo.lock"), given.as_bytes());
        let native = Probe21::native(&twin);
        let after = Probe21::lock(&twin);
        println!(
            "PROBE b {case} natively: {} {:?} {:?}; cargo run wrote the lockfile anew {}",
            native.0,
            native.1,
            native.2,
            after.as_deref() != Some(given.as_str())
        );
        for (way, options) in Probe21::WAYS {
            let project = Probe21::base(&format!("probe21-b-{case}-{way}"));
            Live::put(&project.site.join("Cargo.lock"), given.as_bytes());
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            let first = Probe21::lock(&project);
            let again = live.get("/");
            let second = Probe21::lock(&project);
            let fits = match native.0 {
                true => (reply.status == 200 && reply.body == native.1) || reply.status == 501,
                false => reply.status != 200,
            };
            let same = second == after || reply.status == 501;
            let verdict = match (fits, same) {
                (true, true) => "agree or refused",
                (true, false) => "THE LOCKFILE DIFFERS",
                (false, _) => "DIFFER",
            };
            if verdict != "agree or refused" {
                differing.push(format!("{case} {way}: {verdict}"));
            }
            println!(
                "PROBE b {case} {way}: served {} [{}] {:?}; again {} {:?}; written anew {}; lockfile as natively after the first {} after the second {}; left {:?}; {verdict}",
                reply.status,
                reply.header("x-rusterpret-error"),
                Probe21::short(&reply.body, 300),
                again.status,
                Probe21::short(&again.body, 80),
                second.as_deref() != Some(given.as_str()),
                first == after,
                second == after,
                Probe21::left(&project)
            );
        }
    }
    println!("PROBE b differing: {differing:?}");
}

#[test]
fn probe_c_a_lockfile_that_is_a_link_or_shares_its_file_with_one_outside() {
    use std::os::unix::fs::{MetadataExt, symlink};
    let dependencies = "\n[dependencies]\na = { path = \"a\" }\n";
    let mut differing = Vec::new();
    for case in ["link-outside", "link-inside", "hard-link-outside", "folder"] {
        let lay = |name: &str| {
            let project = Tangle::project(name, dependencies, None);
            let outside = project.directory.join("outside.lock");
            let lock = project.site.join("Cargo.lock");
            match case {
                "link-outside" => {
                    Live::put(&outside, Tangle::SPARE.as_bytes());
                    symlink(&outside, &lock).expect("a link");
                }
                "link-inside" => {
                    Live::put(&project.site.join("kept.lock"), Tangle::SPARE.as_bytes());
                    symlink("kept.lock", &lock).expect("a link");
                }
                "hard-link-outside" => {
                    Live::put(&outside, Tangle::SPARE.as_bytes());
                    fs::hard_link(&outside, &lock).expect("a second name");
                }
                _ => {
                    Live::put(&outside, Tangle::SPARE.as_bytes());
                    fs::create_dir_all(&lock).expect("a folder");
                }
            }
            project
        };
        let twin = lay(&format!("probe21-c-{case}-native"));
        let native = Probe21::native(&twin);
        println!(
            "PROBE c {case} natively: {} {:?} {:?}; the file outside changed {}",
            native.0,
            native.1,
            native.2,
            fs::read(twin.directory.join("outside.lock")).ok().as_deref()
                != Some(Tangle::SPARE.as_bytes())
        );
        for (way, options) in Probe21::WAYS {
            let project = lay(&format!("probe21-c-{case}-{way}"));
            let outside = project.directory.join("outside.lock");
            let before = fs::metadata(&outside).ok().map(|found| (found.ino(), found.mtime_nsec()));
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            let again = live.get("/");
            let after = fs::metadata(&outside).ok().map(|found| (found.ino(), found.mtime_nsec()));
            let changed = fs::read(&outside).ok().as_deref() != Some(Tangle::SPARE.as_bytes())
                || before != after;
            let kind = fs::symlink_metadata(project.site.join("Cargo.lock"))
                .map(|found| match (found.is_symlink(), found.is_dir()) {
                    (true, _) => "link",
                    (_, true) => "folder",
                    _ => "file",
                })
                .unwrap_or("missing");
            if changed {
                differing.push(format!("{case} {way}: THE FILE OUTSIDE CHANGED"));
            }
            println!(
                "PROBE c {case} {way}: served {} [{}] {:?}; again {}; the file outside changed {changed}; Cargo.lock is a {kind}; left {:?}",
                reply.status,
                reply.header("x-rusterpret-error"),
                Probe21::short(&reply.body, 300),
                again.status,
                Probe21::left(&project)
            );
        }
    }
    println!("PROBE c differing: {differing:?}");
}

#[test]
fn probe_d_the_manifest_of_a_library_that_is_not_built_changes_while_the_project_is_prepared() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let rounds: usize = std::env::var("PROBE_ROUNDS")
        .ok()
        .and_then(|given| given.parse().ok())
        .unwrap_or(25);
    let mut differing = Vec::new();
    for (way, options) in Probe21::WAYS {
        let project = Tangle::project(&format!("probe21-d-{way}"), Probe21::DEPENDENCIES, None);
        project.locked();
        let live = project.serve(options, &Project::TOKEN);
        let first = live.get("/");
        let manifest = project.site.join("w/Cargo.toml");
        let base = Tangle::library("w");
        let forms = [
            base.clone(),
            format!("{base}\n[dependencies]\nx = {{ path = \"../x\" }}\n"),
            format!("{base}\n[workspace]\n"),
            String::from("not toml [[[\n"),
            format!("{base}\n[lib]\nproc-macro = true\n"),
            format!("{base}\n[dependencies]\nc = {{ path = \"../c\" }}\n"),
            format!("{base}\n[dependencies]\no = {{ path = \"../../outside\" }}\n"),
        ];
        let stop = AtomicBool::new(false);
        let mut seen: Vec<(u16, String)> = Vec::new();
        thread::scope(|scope| {
            scope.spawn(|| {
                let mut turn = 0usize;
                while !stop.load(Ordering::Relaxed) {
                    match turn % 9 {
                        8 => {
                            let _ = fs::remove_file(&manifest);
                        }
                        form => {
                            let _ = fs::write(&manifest, forms[form % forms.len()].as_bytes());
                        }
                    }
                    turn += 1;
                    thread::sleep(Duration::from_millis(3 + (turn % 7) as u64));
                }
            });
            for round in 0..rounds {
                Live::put(
                    &project.site.join("Cargo.toml"),
                    format!("{}{}\n# round {round}\n", Tangle::PAGE, Probe21::DEPENDENCIES)
                        .as_bytes(),
                );
                let reply = live.get("/");
                seen.push((
                    reply.status,
                    match reply.status {
                        200 => reply.body.clone(),
                        _ => reply.header("x-rusterpret-error").to_owned(),
                    },
                ));
            }
            stop.store(true, Ordering::Relaxed);
        });
        let mut counted: Vec<((u16, String), usize)> = Vec::new();
        for answer in &seen {
            match counted.iter_mut().find(|(known, _)| known == answer) {
                Some((_, count)) => *count += 1,
                None => counted.push((answer.clone(), 1)),
            }
        }
        fs::write(&manifest, base.as_bytes()).expect("the manifest as at the start");
        let _ = fs::remove_file(project.site.join("Cargo.lock"));
        project.locked();
        Live::put(
            &project.site.join("Cargo.toml"),
            format!("{}{}\n# settled\n", Tangle::PAGE, Probe21::DEPENDENCIES).as_bytes(),
        );
        let settled = live.get("/");
        let told = live.told();
        let odd = seen
            .iter()
            .any(|(status, said)| !matches!(status, 200 | 500 | 501) || (*status == 200 && said != "1"));
        if odd || settled.status != 200 || settled.body != "1" || told.contains("panicked") {
            differing.push(format!("{way}"));
        }
        println!(
            "PROBE d {way}: first {} {:?}; {rounds} rounds: {counted:?}; settled {} {:?}; panicked {}; left {:?}",
            first.status,
            first.body,
            settled.status,
            Probe21::short(&settled.body, 300),
            told.contains("panicked"),
            Probe21::left(&project)
        );
    }
    println!("PROBE d differing: {differing:?}");
}

#[test]
fn probe_e_a_manifest_in_a_folder_whose_name_starts_with_a_dot() {
    let secret = "SECRET_LINE_OF_THE_OPERATOR";
    for (case, dependencies) in [
        (
            "another-target",
            "\n[dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \".hidden\" }\n",
        ),
        (
            "built",
            "\n[dependencies]\na = { path = \"a\" }\nw = { path = \".hidden\" }\n",
        ),
    ] {
        for (form, content) in [
            ("broken", format!("{secret} = = 1\n")),
            (
                "sound",
                format!("{}# {secret}\n", Tangle::library("w")),
            ),
        ] {
            for (way, options) in Probe21::WAYS {
                let project = Tangle::project(
                    &format!("probe21-e-{case}-{form}-{way}"),
                    dependencies,
                    None,
                );
                Live::put(&project.site.join(".hidden/Cargo.toml"), content.as_bytes());
                Live::put(&project.site.join(".hidden/src/lib.rs"), Tangle::VALUE.as_bytes());
                let live = project.serve(options, &Project::TOKEN);
                let reply = live.get("/");
                println!(
                    "PROBE e {case} {form} {way}: served {} [{}] {:?}; the answer holds the line {}",
                    reply.status,
                    reply.header("x-rusterpret-error"),
                    Probe21::short(&reply.body, 300),
                    reply.body.contains(secret)
                );
            }
        }
    }
}

#[test]
fn probe_g_a_library_below_a_name_that_starts_with_a_dot() {
    use std::os::unix::fs::symlink;
    let page = |path: &str| {
        format!("\n[dependencies]\na = {{ path = \"a\" }}\n\n[target.'cfg(windows)'.dependencies]\nw = {{ path = \"{path}\" }}\n")
    };
    let mut seen = Vec::new();
    for case in [
        "control",
        "dot",
        "link-to-dot",
        "link-in-the-way-to-dot",
        "dotdot",
        "dot-pipe",
        "nested-dot",
        "dot-below",
        "dot-inside-the-name",
        "built-dot",
        "through-a",
        "through-w",
        "absolute-dot",
        "dot-missing",
        "dot-link-to-plain",
    ] {
        let lay = |name: &str| -> Project {
            let named = match case {
                "dot" | "dot-pipe" | "dot-missing" | "dot-link-to-plain" => ".w",
                "dotdot" => "a/../.w",
                "nested-dot" => "x/.y/w",
                "dot-below" => "w/.v",
                "dot-inside-the-name" => "w.v",
                "link-in-the-way-to-dot" => "l/w",
                _ => "w",
            };
            let dependencies = match case {
                "built-dot" => String::from("\n[dependencies]\na = { path = \"a\" }\nw = { path = \".w\" }\n"),
                "through-a" => String::from("\n[dependencies]\na = { path = \"a\" }\n"),
                "absolute-dot" => String::from("ABSOLUTE"),
                _ => page(named),
            };
            let project = Tangle::project(name, &dependencies, None);
            let site = &project.site;
            let moved = |to: &str| {
                fs::create_dir_all(site.join(to).parent().expect("parent")).expect("folder");
                fs::rename(site.join("w"), site.join(to)).expect("the library moved");
            };
            match case {
                "control" => {}
                "dot" | "dotdot" | "built-dot" => moved(".w"),
                "link-to-dot" => {
                    moved(".v");
                    symlink(".v", site.join("w")).expect("a link");
                }
                "link-in-the-way-to-dot" => {
                    moved(".v/w");
                    symlink(".v", site.join("l")).expect("a link");
                }
                "dot-pipe" => {
                    moved(".w");
                    fs::remove_file(site.join(".w/Cargo.toml")).expect("removed");
                    Orphan::pipe(&site.join(".w/Cargo.toml"));
                }
                "nested-dot" => moved("x/.y/w"),
                "dot-below" => {
                    Live::put(&site.join("w/.v/Cargo.toml"), Tangle::library("w").as_bytes());
                    Live::put(&site.join("w/.v/src/lib.rs"), Tangle::VALUE.as_bytes());
                }
                "dot-inside-the-name" => moved("w.v"),
                "through-a" => {
                    moved(".w");
                    Live::put(
                        &site.join("a/Cargo.toml"),
                        format!("{}\n[target.'cfg(windows)'.dependencies]\nw = {{ path = \"../.w\" }}\n", Tangle::library("a")).as_bytes(),
                    );
                }
                "through-w" => {
                    Live::put(&site.join(".x/Cargo.toml"), Tangle::library("x").as_bytes());
                    Live::put(&site.join(".x/src/lib.rs"), Tangle::VALUE.as_bytes());
                    Live::put(
                        &site.join("w/Cargo.toml"),
                        format!("{}\n[dependencies]\nx = {{ path = \"../.x\" }}\n", Tangle::library("w")).as_bytes(),
                    );
                }
                "absolute-dot" => {
                    moved(".w");
                    let real = fs::canonicalize(site).expect("the folder");
                    Live::put(
                        &site.join("Cargo.toml"),
                        format!("{}{}", Tangle::PAGE, page(&real.join(".w").display().to_string())).as_bytes(),
                    );
                }
                "dot-missing" => fs::remove_dir_all(site.join("w")).expect("removed"),
                "dot-link-to-plain" => symlink("w", site.join(".w")).expect("a link"),
                other => panic!("no case {other}"),
            }
            project
        };
        let native = match case {
            "dot-pipe" => (false, String::from("not run: cargo would wait at the pipe"), String::new()),
            _ => Probe21::native(&lay(&format!("probe21-g-{case}-native"))),
        };
        println!("PROBE g {case} natively: {} {:?} {:?}", native.0, native.1, Probe21::short(&native.2, 160));
        for (way, options) in Probe21::WAYS {
            let project = lay(&format!("probe21-g-{case}-{way}"));
            let began = Instant::now();
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            let took = began.elapsed().as_millis();
            let again = live.get("/");
            let reason = reply
                .body
                .lines()
                .find(|line| line.starts_with("  "))
                .unwrap_or("")
                .trim()
                .to_owned();
            let fits = match (way, native.0, case) {
                (_, _, "dot-pipe") => reply.status != 200,
                ("plain", true, _) => (reply.status == 200 && reply.body == native.1) || reply.status == 501,
                (_, true, _) => (reply.status == 200 && reply.body == native.1) || reply.status == 501,
                (_, false, _) => reply.status != 200,
            };
            println!(
                "PROBE g {case} {way}: served {} [{}] {:?} reason {:?}; again {}; {took} ms; panicked {}; {}",
                reply.status,
                reply.header("x-rusterpret-error"),
                Probe21::short(&reply.body, 60),
                Probe21::short(&reason, 110),
                again.status,
                live.told().contains("panicked"),
                match fits { true => "agree or refused", false => "DIFFER" }
            );
            seen.push(format!("{case} {way} {}", reply.status));
        }
    }
    println!("PROBE g statuses: {seen:?}");
}
