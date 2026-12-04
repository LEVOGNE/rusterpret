use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

struct Probe;

impl Probe {
    fn run(spliced: bool, wait: u64) -> String {
        let (mut near, mut far) = UnixStream::pair().expect("pair");
        let mut child = Command::new("head")
            .args(["-c", "5"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("head");
        let mut input = child.stdin.take().expect("stdin");
        let mut output = child.stdout.take().expect("stdout");
        thread::sleep(Duration::from_millis(wait));
        thread::spawn(move || {
            if spliced {
                let _ = std::io::copy(&mut far, &mut input);
            } else {
                let mut bytes = [0u8; 64];
                while let Ok(count) = far.read(&mut bytes) {
                    if count == 0 || input.write_all(&bytes[..count]).is_err() {
                        break;
                    }
                }
            }
        });
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut text = String::new();
            let _ = output.read_to_string(&mut text);
            let _ = sender.send(text);
        });
        let began = Instant::now();
        near.write_all(b"hello").expect("write");
        let answer = match receiver.recv_timeout(Duration::from_secs(3)) {
            Ok(text) => format!("answered {text:?} after {} ms", began.elapsed().as_millis()),
            Err(_) => {
                let stat = std::fs::read_to_string(format!("/proc/{}/stat", child.id())).unwrap_or_default();
                let state = stat.rsplit(") ").next().and_then(|rest| rest.split(' ').next()).unwrap_or("?").to_owned();
                let wait = std::fs::read_to_string(format!("/proc/{}/wchan", child.id())).unwrap_or_default();
                format!("no answer within 3 s, the reader is in state {state} at {wait}")
            }
        };
        drop(near);
        let _ = child.wait();
        answer
    }
}

fn main() {
    for wait in [0, 300] {
        for spliced in [false, true] {
            let way = if spliced { "io::copy (splice)" } else { "read and write" };
            println!("reader waiting for {wait} ms, {way}: {}", Probe::run(spliced, wait));
        }
    }
}
