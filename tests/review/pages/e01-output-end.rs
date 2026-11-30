use std::cell::RefCell;
use std::io::{self, BufWriter, LineWriter, Write};

struct Farewell(&'static str);
impl Drop for Farewell {
    fn drop(&mut self) {
        print!("<{}>", self.0);
    }
}
struct ErrFarewell(&'static str);
impl Drop for ErrFarewell {
    fn drop(&mut self) {
        eprint!("<{}>", self.0);
    }
}
struct FlushOnDrop;
impl Drop for FlushOnDrop {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = write!(out, "<flushing>");
        let _ = out.flush();
    }
}

thread_local! {
    static LAST: RefCell<Option<Farewell>> = const { RefCell::new(None) };
    static LAST_ERR: RefCell<Option<ErrFarewell>> = const { RefCell::new(None) };
    static WRITER: RefCell<Option<BufWriter<io::Stdout>>> = const { RefCell::new(None) };
    static LINE: RefCell<Option<LineWriter<io::Stdout>>> = const { RefCell::new(None) };
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            print!("a");
            eprint!("b");
            print!("c");
            eprint!("d");
        }
        1 => {
            print!("partial out ");
            eprintln!("full err");
            print!("more partial out");
        }
        2 => {
            println!("line");
            eprint!("err tail");
            print!("out tail");
        }
        3 => {
            let mut out = io::stdout();
            let mut err = io::stderr();
            write!(out, "o1 ").unwrap();
            write!(err, "e1 ").unwrap();
            write!(out, "o2 ").unwrap();
            out.flush().unwrap();
            write!(err, "e2 ").unwrap();
            write!(out, "o3").unwrap();
        }
        4 => {
            let out = io::stdout();
            let mut lock = out.lock();
            write!(lock, "locked ").unwrap();
            writeln!(lock, "line").unwrap();
            write!(lock, "tail").unwrap();
            drop(lock);
            print!(" after");
        }
        5 => {
            let mut lock = io::stdout().lock();
            write!(lock, "held to the end").unwrap();
            let leaked = Box::leak(Box::new(lock));
            write!(leaked, ", written through the leak").unwrap();
        }
        6 => {
            let mut lock = io::stderr().lock();
            write!(lock, "stderr lock").unwrap();
            std::mem::forget(lock);
            print!(" stdout after");
        }
        7 => {
            let mut buffered = BufWriter::new(io::stdout());
            write!(buffered, "buffered one, ").unwrap();
            print!("direct, ");
            write!(buffered, "buffered two").unwrap();
        }
        8 => {
            let mut buffered = BufWriter::new(io::stdout());
            write!(buffered, "forgotten buffer, never written").unwrap();
            print!("direct");
            std::mem::forget(buffered);
        }
        9 => {
            let mut buffered = BufWriter::with_capacity(8, io::stdout());
            write!(buffered, "0123").unwrap();
            print!("[a]");
            write!(buffered, "4567").unwrap();
            print!("[b]");
            write!(buffered, "89").unwrap();
            print!("[c]");
            buffered.flush().unwrap();
            print!("[d]");
        }
        10 => {
            let mut line = LineWriter::new(io::stdout());
            write!(line, "no newline, ").unwrap();
            print!("[direct 1]");
            writeln!(line, "newline").unwrap();
            print!("[direct 2]");
            write!(line, "tail").unwrap();
        }
        11 => {
            let mut line = LineWriter::new(io::stderr());
            write!(line, "err line writer ").unwrap();
            print!("[out]");
            write!(line, "one\ntwo").unwrap();
            print!("[out again]");
        }
        12 => {
            WRITER.set(Some(BufWriter::new(io::stdout())));
            WRITER.with_borrow_mut(|w| write!(w.as_mut().unwrap(), "from a thread-local buffer").unwrap());
            print!("direct ");
        }
        13 => {
            LINE.set(Some(LineWriter::new(io::stdout())));
            LINE.with_borrow_mut(|w| write!(w.as_mut().unwrap(), "line\nrest in thread-local").unwrap());
            print!("[direct]");
        }
        14 => {
            LAST.set(Some(Farewell("thread-local farewell")));
            LAST_ERR.set(Some(ErrFarewell("thread-local err farewell")));
            let _local = Farewell("local");
            let _local_err = ErrFarewell("local err");
            print!("body ");
        }
        15 => {
            let _flush = FlushOnDrop;
            print!("before ");
            eprint!("err before ");
        }
        16 => {
            let long = "x".repeat(70_000);
            print!("{long}");
        }
        17 => {
            for i in 0..2000 {
                print!("{i},");
                if i % 500 == 0 {
                    eprint!("[{i}]");
                }
            }
        }
        18 => {
            let mut out = io::stdout();
            out.write_all(&[b'a'; 1024]).unwrap();
            out.write_all(b"\n").unwrap();
            out.write_all(&[b'b'; 1023]).unwrap();
            io::stderr().write_all(&[b'c'; 3]).unwrap();
            out.write_all(&[b'd'; 2000]).unwrap();
        }
        19 => {
            let n = io::stdout().write(b"short write").unwrap();
            let v = io::stdout().write_vectored(&[io::IoSlice::new(b" one"), io::IoSlice::new(b" two")]).unwrap();
            print!(" {n} {v}");
        }
        20 => {
            print!("\n");
            print!("\n\n");
            print!("");
            eprint!("");
            print!("x\n\ny");
        }
        21 => {
            print!("tab\there\r\ncrlf\x00nul\x1b[0mescape ünïcödé 日本 \u{1F600}");
        }
        22 => {
            io::stdout().write_all(&[0xff, 0xfe, b'a', 0x80]).unwrap();
        }
        23 => {
            let out = io::stdout();
            let handle = &out;
            let mut a = handle.lock();
            write!(a, "first lock, ").unwrap();
            drop(a);
            let mut b = handle.lock();
            write!(b, "second lock").unwrap();
        }
        24 => {
            dbg!(x);
            dbg!(x + 1, "two");
            let y = dbg!(x * 2) + 1;
            print!("{y}");
        }
        25 => {
            print!("{:>10}|{:<10}|{:^10}|{:+}|{:#x}|{:#b}|{:08.3}|{:e}", "r", "l", "c", x, x, x, 3.14159, 1234.5);
        }
        26 => {
            let mut out = io::stdout().lock();
            for chunk in ["partial ", "writes ", "no ", "newline"] {
                out.write_all(chunk.as_bytes()).unwrap();
            }
            std::mem::forget(out);
            eprint!("[err after forgotten lock]");
        }
        _ => {}
    }
    x
}
