use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

struct OwnChild(Child);

impl Drop for OwnChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["native", "macOS probe"] {
        println!("darwin-169a macOS probe");
        std::process::exit(17);
    }
    assert_eq!(args[0], "server");
    let base = Path::new(&args[1]);
    let first = args[2].parse::<u16>().unwrap();
    let expected_child_port = first + 1;
    let parent = TcpListener::bind(("127.0.0.1", first)).unwrap();
    let cache = base.join("direkt-cache");
    let site = base.join("direkt-site");
    std::fs::create_dir(&cache).unwrap();
    std::fs::create_dir(&site).unwrap();
    let old = cache.join("0.1.20-2-nightly-old");
    std::fs::create_dir_all(old.join("library")).unwrap();
    std::fs::File::create(old.join("library/lib.rlib"))
        .unwrap()
        .set_len(2_000_000)
        .unwrap();
    std::fs::write(old.join("ready"), b"").unwrap();
    std::fs::write(site.join("index.rs"), "pub fn run() -> i32 { 7 }\n").unwrap();
    println!("fixture=0.1.20-2-nightly-old marker=ready library_bytes=2000000");
    let (reader, writer) = std::io::pipe().unwrap();
    let child = Command::new(base.join("build/debug/rusterpret"))
        .args(["serve", "--port", "0"])
        .current_dir(site)
        .env("RUSTERPRET_CACHE", cache)
        .env("RUSTERPRET_TETHER", "1")
        .stdin(Stdio::piped())
        .stdout(writer.try_clone().unwrap())
        .stderr(writer)
        .spawn()
        .unwrap();
    let mut child = OwnChild(child);
    println!("parent_pid={} child_pid={}", std::process::id(), child.0.id());
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            if send.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    let address = format!("http://127.0.0.1:{expected_child_port}/");
    let mut seen_address = false;
    loop {
        let line = receive.recv_timeout(Duration::from_secs(90)).unwrap();
        println!("{line}");
        if line.starts_with("http://") {
            assert_eq!(line, address);
            seen_address = true;
        }
        if line.starts_with("rusterpret: the cache folder holds ") {
            assert!(seen_address);
            assert!(line.contains("1 prepared library of other versions, 2 MB"));
            break;
        }
    }
    let mut request = TcpStream::connect(("127.0.0.1", expected_child_port)).unwrap();
    request.set_read_timeout(Some(Duration::from_secs(180))).unwrap();
    write!(request, "GET / HTTP/1.1\r\nHost: 127.0.0.1:{expected_child_port}\r\nConnection: close\r\n\r\n").unwrap();
    let mut response = String::new();
    request.read_to_string(&mut response).unwrap();
    let status = response.lines().next().unwrap();
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert_eq!(response.split_once("\r\n\r\n").unwrap().1, "7");
    loop {
        let line = receive.recv_timeout(Duration::from_secs(10)).unwrap();
        println!("{line}");
        if line.starts_with("GET / -> 200 OK") {
            break;
        }
    }
    println!("HTTP-Kontrolle: {status}, Antwort 7");
    drop(child.0.stdin.take());
    let exit = child.0.wait().unwrap();
    println!("Serverende: {exit}");
    assert!(exit.success());
    drop(parent);
}
