use std::cell::RefCell;
use std::fmt::Write as FmtWrite;
use std::io::{self, BufWriter, IsTerminal, LineWriter, Read, Write};

struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) {
        let mut out = io::stdout().lock();
        let _ = write!(out, "[{} leaves]", self.0);
    }
}
struct ErrGuard;
impl Drop for ErrGuard {
    fn drop(&mut self) {
        let _ = io::stderr().write_all(b"[err guard]");
        let _ = io::stderr().flush();
    }
}
struct Tee<W: Write> {
    inner: W,
    copied: usize,
}
impl<W: Write> Write for Tee<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.copied += n;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
thread_local! {
    static HELD: RefCell<Option<io::StdoutLock<'static>>> = const { RefCell::new(None) };
    static LATE: RefCell<Option<Guard>> = const { RefCell::new(None) };
}
fn write_to(target: &mut dyn Write, text: &str) -> io::Result<()> {
    target.write_all(text.as_bytes())
}
fn generic_write<W: Write>(mut target: W, text: &str) -> W {
    let _ = writeln!(target, "{text}");
    target
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            for i in 0..60_000 {
                println!("line {i} of a long output that is flushed line by line");
            }
        }
        1 => {
            let mut out = BufWriter::with_capacity(1 << 16, io::stdout());
            for i in 0..100_000 {
                let _ = write!(out, "{i};");
            }
        }
        2 => {
            println!("{} {}", io::stdout().is_terminal(), io::stderr().is_terminal());
        }
        3 => {
            let mut stdout = io::stdout();
            let mut stderr = io::stderr();
            write_to(&mut stdout, "dyn stdout, ").unwrap();
            write_to(&mut stderr, "dyn stderr, ").unwrap();
            let mut lock = stdout.lock();
            write_to(&mut lock, "dyn lock, ").unwrap();
            let mut sink = io::sink();
            write_to(&mut sink, "nowhere").unwrap();
            let mut buffer: Vec<u8> = Vec::new();
            write_to(&mut buffer, "into a vec").unwrap();
            drop(lock);
            print!("{}", buffer.len());
        }
        4 => {
            let stdout = generic_write(io::stdout(), "generic stdout");
            let lock = generic_write(stdout.lock(), "generic lock");
            drop(lock);
            let stderr = generic_write(io::stderr(), "generic stderr");
            let _ = generic_write(&stderr, "by reference");
            let _ = generic_write(&mut io::stdout(), "by mutable reference");
            let boxed: Box<dyn Write> = Box::new(io::stdout());
            let _ = generic_write(boxed, "boxed dyn");
        }
        5 => {
            let mut tee = Tee { inner: io::stdout(), copied: 0 };
            write!(tee, "through a tee {x}").unwrap();
            let mut nested = Tee { inner: LineWriter::new(Tee { inner: io::stderr(), copied: 0 }), copied: 0 };
            write!(nested, "nested\nrest").unwrap();
            print!(" {} {}", tee.copied, nested.copied);
        }
        6 => {
            HELD.set(Some(io::stdout().lock()));
            HELD.with_borrow_mut(|held| write!(held.as_mut().unwrap(), "through a lock kept in a thread-local").unwrap());
            print!(", and directly");
        }
        7 => {
            LATE.set(Some(Guard("thread-local guard")));
            let _first = Guard("first local");
            let _second = ErrGuard;
            let _third = Guard("third local");
            print!("body");
        }
        8 => {
            let mut line = String::new();
            for i in 0..50 {
                write!(line, "{i:03}").unwrap();
            }
            println!("{line}");
            print!("{}", &line[..75]);
            eprintln!("{}", &line[75..]);
        }
        9 => {
            let stdout = io::stdout();
            let mut first = BufWriter::new(stdout.lock());
            write!(first, "buffered under a lock, ").unwrap();
            first.flush().unwrap();
            let lock = first.into_inner().ok();
            drop(lock);
            let (mut writer, pending) = {
                let mut again = BufWriter::new(io::stdout());
                write!(again, "pending bytes").unwrap();
                again.into_parts()
            };
            let pending = pending.unwrap_or_default();
            write!(writer, "[{}]", pending.len()).unwrap();
        }
        10 => {
            let mut empty = io::empty();
            let mut text = String::new();
            let read = empty.read_to_string(&mut text).unwrap();
            let mut cursor = io::Cursor::new(b"cursor data".to_vec());
            let mut part = [0u8; 6];
            cursor.read_exact(&mut part).unwrap();
            let copied = io::copy(&mut cursor, &mut io::stdout()).unwrap();
            print!(" {read} {} {copied}", String::from_utf8_lossy(&part));
        }
        11 => {
            print!("\u{feff}bom first, then \r carriage return, then backspace\u{8}, form feed\u{c}");
        }
        12 => {
            println!();
            eprintln!();
            println!();
        }
        13 => {
            let stdout = io::stdout();
            let a = stdout.lock();
            let b = stdout.lock();
            let mut c = io::stdout().lock();
            write!(c, "three locks at once").unwrap();
            drop(a);
            drop(b);
        }
        14 => {
            std::io::stdout().write_all(&vec![b'z'; 3_000_000]).unwrap();
        }
        _ => {}
    }
    x
}
