use std::env;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use rusterpret_browser::{Analysis, Delivery, Door};

struct Engine;

impl Engine {
    fn give(bytes: &[u8]) {
        Door::pass(Door::BEGIN, bytes.len() as f64, 0.0);
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            let low = u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
            let high = u32::from_le_bytes([word[4], word[5], word[6], word[7]]);
            Door::pass(Door::FEED, f64::from(low), f64::from(high));
        }
    }

    fn load(program: &[u8]) -> Result<String, String> {
        Self::give(program);
        match Door::pass(Door::LOAD, 0.0, 0.0) == 0.0 {
            true => Ok(Door::text()),
            false => Err(Door::text()),
        }
    }

    fn start() -> Result<(), String> {
        match Door::pass(Door::START, 0.0, 0.0) == 0.0 {
            true => Ok(()),
            false => Err(Door::text()),
        }
    }

    fn number(value: i64) {
        let bits = value as u64;
        let (low, high) = (bits as u32, (bits >> 32) as u32);
        Door::pass(Door::NUMBER, f64::from(low), f64::from(high));
    }

    fn text(value: &str) {
        Self::give(value.as_bytes());
        Door::pass(Door::TEXT, 0.0, 0.0);
    }

    fn answer() -> i64 {
        let low = Door::pass(Door::LOW, 0.0, 0.0) as u64;
        let high = Door::pass(Door::HIGH, 0.0, 0.0) as u64;
        (low | high << 32) as i64
    }

    fn escaped(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('\n', "\\n")
            .replace('\t', "\\t")
            .replace('\r', "\\r")
    }

    fn line(class: f64) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}",
            class,
            Door::pass(Door::STATUS, 0.0, 0.0),
            Door::pass(Door::TROUBLE, 0.0, 0.0),
            Door::pass(Door::STEPS, 0.0, 0.0),
            Self::escaped(&Door::text()),
            Self::escaped(&String::from_utf8_lossy(&Door::printed()))
        )
    }
}

struct Calls;

impl Calls {
    const CLOCK: &'static str = "@clock";
    const BUDGET: &'static str = "@budget";
    const PROCESS: &'static str = "@process";
    const NUMBER: char = '#';

    fn run(program: &Path, mode: &str) -> Result<(), String> {
        let bytes = fs::read(program).map_err(|error| error.to_string())?;
        Engine::load(&bytes)?;
        let kept = mode == "keep";
        if kept {
            Engine::start()?;
        }
        let mut out = io::stdout().lock();
        for line in io::stdin().lock().lines() {
            let line = line.map_err(|error| error.to_string())?;
            let fields: Vec<&str> = line.split('\t').collect();
            let numbers = |from: usize| -> Vec<f64> {
                fields[from..]
                    .iter()
                    .map(|field| field.parse().unwrap_or(0.0))
                    .collect()
            };
            match fields[0] {
                Self::CLOCK => {
                    let given = numbers(1);
                    Door::pass(Door::CLOCK, given[0], given[1]);
                    continue;
                }
                Self::BUDGET => {
                    Door::pass(Door::BUDGET, numbers(1)[0], 0.0);
                    continue;
                }
                Self::PROCESS => {
                    Door::pass(Door::PROCESS, numbers(1)[0], 0.0);
                    continue;
                }
                _ => {}
            }
            let given = if line.is_empty() {
                &[][..]
            } else {
                &fields[..]
            };
            for field in given {
                match field.strip_prefix(Self::NUMBER) {
                    Some(number) => Engine::number(number.parse::<i128>().unwrap_or(0) as i64),
                    None => Engine::text(field),
                }
            }
            let operation = if kept { Door::CALL } else { Door::ONCE };
            let class = Door::pass(operation, 0.0, 0.0);
            writeln!(out, "{}", Engine::line(class)).map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

struct Measure;

impl Measure {
    fn inputs(path: &Path) -> Result<Vec<Vec<i64>>, String> {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        Ok(text
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(|field| field.parse().unwrap_or(0))
                    .collect()
            })
            .collect())
    }

    fn run(program: &Path, mode: &str, inputs: &Path, runs: usize) -> Result<(), String> {
        let bytes = fs::read(program).map_err(|error| error.to_string())?;
        let inputs = Self::inputs(inputs)?;
        let kept = mode == "keep";
        let operation = if kept { Door::CALL } else { Door::ONCE };
        for run in 0..runs {
            Engine::load(&bytes)?;
            if kept {
                Engine::start()?;
            }
            let mut times = Vec::with_capacity(inputs.len());
            let (mut steps, mut sum) = (0u64, 0u64);
            for input in &inputs {
                let began = Instant::now();
                for value in input {
                    Engine::number(*value);
                }
                let class = Door::pass(operation, 0.0, 0.0);
                let answer = Engine::answer();
                let used = Door::pass(Door::STEPS, 0.0, 0.0);
                times.push(began.elapsed().as_nanos() as u64);
                if class != 0.0 {
                    return Err(format!("call {} failed: {}", times.len(), Door::text()));
                }
                steps += used as u64;
                sum = sum.rotate_left(5) ^ answer as u64;
            }
            let total: u64 = times.iter().sum();
            times.sort_unstable();
            let at = |share: usize| times[(times.len() - 1) * share / 100];
            println!(
                "run {} calls {} steps {} per_call {:.1} ns_median {} ns_p95 {} ns_p99 {} ns_max {} ns_mean {:.0} checksum {:016x}",
                run + 1,
                times.len(),
                steps,
                steps as f64 / times.len() as f64,
                at(50),
                at(95),
                at(99),
                at(100),
                total as f64 / times.len() as f64,
                sum
            );
        }
        Ok(())
    }
}

struct Held {
    source: String,
    delivery: Delivery,
    version: u64,
}

struct Reply {
    status: &'static str,
    kind: &'static str,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Reply {
    const POLICY: &'static str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; manifest-src 'self'; base-uri 'none'; form-action 'none'";
    const TEXT: &'static str = "text/plain; charset=utf-8";

    fn of(status: &'static str, kind: &'static str, body: Vec<u8>) -> Reply {
        Reply {
            status,
            kind,
            headers: Vec::new(),
            body,
        }
    }

    fn text(status: &'static str, text: &str) -> Reply {
        Self::of(status, Self::TEXT, text.as_bytes().to_vec())
    }

    fn header(mut self, name: &'static str, value: String) -> Reply {
        self.headers.push((name, value));
        self
    }

    fn send(&self, mut stream: &TcpStream, head: bool) -> io::Result<()> {
        let mut text = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nContent-Security-Policy: {}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Embedder-Policy: require-corp\r\nCross-Origin-Resource-Policy: same-origin\r\n",
            self.status,
            self.kind,
            self.body.len(),
            Self::POLICY
        );
        for (name, value) in &self.headers {
            text.push_str(&format!("{name}: {value}\r\n"));
        }
        text.push_str("\r\n");
        stream.write_all(text.as_bytes())?;
        if !head {
            stream.write_all(&self.body)?;
        }
        stream.flush()
    }
}

struct Site {
    folder: PathBuf,
    module: PathBuf,
    page: PathBuf,
    analysis: Analysis,
    held: Option<Held>,
    issued: u64,
}

impl Site {
    const OK: &'static str = "200 OK";
    const MISSING: &'static str = "404 Not Found";
    const FAILED: &'static str = "500 Internal Server Error";
    const REFUSED: &'static str = "405 Method Not Allowed";
    const TARGET: &'static str = env!("RUSTERPRET_BROWSER_HOST");
    const FILES: [(&'static str, &'static str, &'static str); 5] = [
        ("/", "index.html", "text/html; charset=utf-8"),
        ("/styles.css", "styles.css", "text/css; charset=utf-8"),
        ("/app.js", "app.js", "text/javascript; charset=utf-8"),
        ("/favicon.svg", "favicon.svg", "image/svg+xml"),
        (
            "/manifest.webmanifest",
            "manifest.webmanifest",
            "application/manifest+json",
        ),
    ];
    const LONGEST: usize = 16 * 1024;
    const PATIENCE: Duration = Duration::from_secs(5);

    fn file(path: &Path, kind: &'static str) -> Reply {
        match fs::read(path) {
            Ok(bytes) => Reply::of(Self::OK, kind, bytes),
            Err(error) => Reply::text(Self::MISSING, &format!("{}: {error}", path.display())),
        }
    }

    fn program(&mut self) -> Reply {
        let began = Instant::now();
        let source = match fs::read_to_string(&self.page) {
            Ok(source) => source,
            Err(error) => {
                return Reply::text(Self::MISSING, &format!("{}: {error}", self.page.display()));
            }
        };
        let changed = self.analysis.changed();
        let fresh =
            !changed.is_empty() || self.held.as_ref().is_none_or(|held| held.source != source);
        if !changed.is_empty() {
            println!("changed since the last preparation: {}", changed.join(", "));
        }
        if fresh {
            let name = self
                .page
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let root = self.page.parent().unwrap_or(Path::new(".")).to_path_buf();
            let delivery = match self.analysis.prepare(&name, &source, &root) {
                Ok(delivery) => delivery,
                Err(error) => Delivery::Rejected(
                    "compiler",
                    format!(
                        "rusterpret: the analysis process ended while analysing {name}: {error}"
                    ),
                ),
            };
            self.issued += 1;
            self.held = Some(Held {
                source,
                delivery,
                version: self.issued,
            });
        }
        let Some(held) = &self.held else {
            return Reply::text(Self::FAILED, "nothing is prepared");
        };
        let millis = format!("{:.3}", began.elapsed().as_secs_f64() * 1000.0);
        let share = if fresh { "fresh" } else { "reused" };
        let read = self.analysis.read();
        let reply = match &held.delivery {
            Delivery::Ready(program) => {
                println!(
                    "program version {} {share}, {} bytes, {millis} ms",
                    held.version,
                    program.len()
                );
                Reply::of(Self::OK, "application/octet-stream", program.clone())
                    .header("X-Rusterpret-Target", String::from(Self::TARGET))
            }
            Delivery::Rejected(trouble, report) => {
                println!(
                    "program version {} {share}, {trouble}, {millis} ms",
                    held.version
                );
                Reply::text(Self::FAILED, report)
                    .header("X-Rusterpret-Error", String::from(*trouble))
            }
        };
        let files = read.iter().filter_map(|path| Path::new(path).file_name());
        let files: Vec<String> = files
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        reply
            .header("X-Rusterpret-Sources", files.join(" "))
            .header("X-Rusterpret-Version", held.version.to_string())
            .header("X-Rusterpret-Prepared", String::from(share))
            .header("X-Rusterpret-Preparation", millis)
    }

    fn reply(&mut self, method: &str, path: &str) -> Reply {
        if !matches!(method, "GET" | "HEAD") {
            return Reply::text(Self::REFUSED, "This server answers GET and HEAD.")
                .header("Allow", String::from("GET, HEAD"));
        }
        let path = path.split('?').next().unwrap_or(path);
        if let Some((_, name, kind)) = Self::FILES.iter().find(|(known, ..)| *known == path) {
            return Self::file(&self.folder.join(name), kind);
        }
        match path {
            "/vm.wasm" => Self::file(&self.module, "application/wasm"),
            "/source" => Self::file(&self.page, Reply::TEXT),
            "/program" => self.program(),
            _ => Reply::text(Self::MISSING, "Nothing is served at this address."),
        }
    }

    fn request(stream: &TcpStream) -> io::Result<(String, String)> {
        stream.set_read_timeout(Some(Self::PATIENCE))?;
        let mut bytes = Vec::new();
        let mut chunk = [0u8; 1024];
        let mut reader = stream;
        while !bytes.windows(4).any(|window| window == b"\r\n\r\n") {
            let count = reader.read(&mut chunk)?;
            if count == 0 || bytes.len() > Self::LONGEST {
                return Err(io::Error::other("no complete request"));
            }
            bytes.extend_from_slice(&chunk[..count]);
        }
        let text = String::from_utf8_lossy(&bytes);
        let mut parts = text.lines().next().unwrap_or_default().split(' ');
        let (method, path) = (
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        );
        Ok((method.to_owned(), path.to_owned()))
    }

    fn serve(port: u16, site: Site) -> Result<(), String> {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|error| error.to_string())?;
        let site = Arc::new(Mutex::new(site));
        let worker = {
            let mut site = site.lock().unwrap_or_else(PoisonError::into_inner);
            site.analysis.warm().map_err(|error| error.to_string())?
        };
        println!(
            "serving http://127.0.0.1:{port}/ as process {}, analysis process {worker}",
            std::process::id()
        );
        for stream in listener.incoming().flatten() {
            let site = Arc::clone(&site);
            thread::spawn(move || {
                let Ok((method, path)) = Self::request(&stream) else {
                    return;
                };
                let began = Instant::now();
                let reply = site
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .reply(&method, &path);
                let sent = reply.send(&stream, method == "HEAD");
                println!(
                    "{method} {path} -> {} ({} bytes, {:.3} ms{})",
                    reply.status,
                    reply.body.len(),
                    began.elapsed().as_secs_f64() * 1000.0,
                    if sent.is_err() { ", not sent" } else { "" }
                );
            });
        }
        Ok(())
    }
}

struct Tool;

impl Tool {
    const USAGE: &'static str = "usage:\n  probe program <rusterpret> <library> <folder> <page.rs> <out> [repeats]\n  probe call <program> <once|keep>\n  probe about <program>\n  probe measure <program> <once|keep> <inputs> <runs>\n  probe serve <port> <rusterpret> <library> <page folder> <vm.wasm> <page.rs>";

    fn program(arguments: &[String]) -> Result<(), String> {
        let [command, library, root, name, out, rest @ ..] = arguments else {
            return Err(String::from(Self::USAGE));
        };
        let repeats: usize = rest.first().and_then(|text| text.parse().ok()).unwrap_or(1);
        let root = Path::new(root);
        let source = fs::read_to_string(root.join(name)).map_err(|error| error.to_string())?;
        let mut analysis = Analysis::new(Path::new(command), Path::new(library));
        for turn in 0..repeats {
            let began = Instant::now();
            let delivery = analysis
                .prepare(name, &source, root)
                .map_err(|error| error.to_string())?;
            let millis = began.elapsed().as_secs_f64() * 1000.0;
            match delivery {
                Delivery::Ready(program) => {
                    eprintln!(
                        "turn {} ready, {} bytes, {millis:.3} ms",
                        turn + 1,
                        program.len()
                    );
                    fs::write(out, program).map_err(|error| error.to_string())?;
                }
                Delivery::Rejected(trouble, report) => {
                    return Err(format!("{trouble} after {millis:.3} ms\n{report}"));
                }
            }
        }
        Ok(())
    }

    fn serve(arguments: &[String]) -> Result<(), String> {
        let [port, command, library, folder, module, page] = arguments else {
            return Err(String::from(Self::USAGE));
        };
        let port = port.parse().map_err(|_| String::from(Self::USAGE))?;
        let site = Site {
            folder: PathBuf::from(folder),
            module: PathBuf::from(module),
            page: PathBuf::from(page),
            analysis: Analysis::new(Path::new(command), Path::new(library)),
            held: None,
            issued: 0,
        };
        Site::serve(port, site)
    }

    fn run() -> ExitCode {
        let arguments: Vec<String> = env::args().skip(1).collect();
        let outcome = match arguments.split_first() {
            Some((command, rest)) => match (command.as_str(), rest) {
                ("program", rest) => Self::program(rest),
                ("call", [program, mode]) => Calls::run(Path::new(program), mode),
                ("about", [program]) => fs::read(program)
                    .map_err(|error| error.to_string())
                    .and_then(|bytes| Engine::load(&bytes))
                    .map(|_| println!("{}", Door::weighed())),
                ("measure", [program, mode, inputs, runs]) => Measure::run(
                    Path::new(program),
                    mode,
                    Path::new(inputs),
                    runs.parse().unwrap_or(1),
                ),
                ("serve", rest) => Self::serve(rest),
                _ => Err(String::from(Self::USAGE)),
            },
            None => Err(String::from(Self::USAGE)),
        };
        match outcome {
            Ok(()) => ExitCode::SUCCESS,
            Err(text) => {
                eprintln!("{text}");
                ExitCode::FAILURE
            }
        }
    }
}

fn main() -> ExitCode {
    Tool::run()
}
