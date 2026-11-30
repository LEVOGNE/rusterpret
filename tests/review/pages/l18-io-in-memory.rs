use std::fmt::Write as FmtWrite;
use std::io::{self, BufRead, BufReader, BufWriter, Cursor, IoSlice, LineWriter, Read, Seek, SeekFrom, Write};

macro_rules! show {
    ($out:expr, $label:expr, ($($item:expr),+ $(,)?)) => {{
        let _ = write!($out, "{}:", $label);
        $(let _ = write!($out, " {:?}", $item);)+
        let _ = writeln!($out);
    }};
    ($out:expr, $label:expr, $item:expr) => {{
        let _ = writeln!($out, "{}: {:?}", $label, $item);
    }};
}
fn digest(data: &[u8]) -> (usize, u64) {
    (data.len(), data.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3)))
}
struct Slow<R> {
    inner: R,
    step: usize,
    calls: usize,
}
impl<R: Read> Read for Slow<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.calls += 1;
        let limit = buffer.len().min(self.step);
        self.inner.read(&mut buffer[..limit])
    }
}
struct Limited {
    data: Vec<u8>,
    room: usize,
    flushes: usize,
}
impl Write for Limited {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if self.room == 0 {
            return Err(io::Error::new(io::ErrorKind::WriteZero, "the target is full"));
        }
        let take = buffer.len().min(self.room).min(7);
        self.data.extend_from_slice(&buffer[..take]);
        self.room -= take;
        Ok(take)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        Ok(())
    }
}

pub fn run(x: i32) -> String {
    let lines = 20 + x.rem_euclid(6) as usize * 150;
    let text: String = (0..lines).map(|i| format!("{i:04};Zeile {i} mit Größe & Maß;{}{}", "x".repeat(i % 40), if i % 7 == 3 { "\r\n" } else { "\n" })).collect();
    let bytes = text.as_bytes();
    let mut out = String::new();

    let reader = BufReader::new(bytes);
    let collected: Vec<String> = reader.lines().map_while(Result::ok).collect();
    show!(out, "lines", (collected.len(), collected.iter().map(String::len).sum::<usize>(), collected.last(), collected.iter().filter(|l| l.ends_with('\r')).count()));
    let small = BufReader::with_capacity(5, bytes);
    let split: Vec<Vec<u8>> = small.split(b';').map_while(Result::ok).collect();
    show!(out, "split", (split.len(), split.iter().map(Vec::len).max(), split.get(1).map(|s| String::from_utf8_lossy(s).into_owned())));
    let mut reader = BufReader::with_capacity(16, Slow { inner: bytes, step: 3, calls: 0 });
    let mut first = String::new();
    let mut second = Vec::new();
    let n1 = reader.read_line(&mut first).unwrap_or(0);
    let n2 = reader.read_until(b';', &mut second).unwrap_or(0);
    let skipped = reader.skip_until(b'\n').unwrap_or(0);
    let buffered = reader.buffer().len();
    let filled = reader.fill_buf().map(<[u8]>::len).unwrap_or(0);
    reader.consume(2);
    let mut rest = String::new();
    let n3 = reader.read_to_string(&mut rest).unwrap_or(0);
    show!(out, "buffered", (n1, first.trim_end(), n2, String::from_utf8_lossy(&second), skipped, buffered <= 16, filled > 0, n3, digest(rest.as_bytes()), reader.into_inner().calls > 10));

    let mut cursor = Cursor::new(bytes);
    let mut head = [0u8; 10];
    cursor.read_exact(&mut head).unwrap_or(());
    let position = cursor.position();
    let end = cursor.seek(SeekFrom::End(-12)).unwrap_or(0);
    let mut tail = Vec::new();
    let tail_read = cursor.read_to_end(&mut tail).unwrap_or(0);
    let back = cursor.seek(SeekFrom::Current(-5)).unwrap_or(0);
    let rewound = cursor.rewind().is_ok();
    let stream = cursor.stream_position().unwrap_or(99);
    let before_start = cursor.seek(SeekFrom::Current(-1)).map_err(|e| e.kind());
    let mut taken = String::new();
    cursor.by_ref().take(25).read_to_string(&mut taken).unwrap_or(0);
    let chained: Vec<u8> = (&b"head:"[..]).chain(&bytes[..10]).chain(io::repeat(b'!').take(3)).chain(io::empty()).bytes().map_while(Result::ok).collect();
    show!(out, "cursor", (String::from_utf8_lossy(&head), position, end, tail_read, String::from_utf8_lossy(&tail), back, rewound, stream, before_start, taken, String::from_utf8_lossy(&chained)));
    let mut short = Cursor::new(&bytes[..5]);
    let mut big = [0u8; 9];
    show!(out, "short", (short.read_exact(&mut big).map_err(|e| (e.kind(), e.to_string())), short.read(&mut big).ok(), (&bytes[..0]).read(&mut big).ok(), io::empty().read_to_end(&mut Vec::new()).ok()));

    let mut target: Vec<u8> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if i % 3 == 0 { writeln!(target, "{i}: {line}").unwrap_or(()) } else { target.write_all(line.as_bytes()).unwrap_or(()) }
    }
    let vectored = target.write_vectored(&[IoSlice::new(b"one "), IoSlice::new(b"two "), IoSlice::new(b"three")]).unwrap_or(0);
    show!(out, "vec writer", (digest(&target), vectored, target.flush().is_ok()));
    let mut buffered = BufWriter::with_capacity(64, Vec::new());
    for chunk in bytes.chunks(37) {
        buffered.write_all(chunk).unwrap_or(());
    }
    let pending = buffered.buffer().len();
    let inner_before = buffered.get_ref().len();
    let written = buffered.into_inner().map(|v| digest(&v)).map_err(|e| e.to_string());
    show!(out, "buf writer", (pending, inner_before <= bytes.len(), written, digest(bytes)));
    let mut by_line = LineWriter::new(Vec::new());
    by_line.write_all(b"no newline yet").unwrap_or(());
    let before = by_line.get_ref().len();
    by_line.write_all(b" - now\nrest").unwrap_or(());
    let after = by_line.get_ref().len();
    let finished = by_line.into_inner().map(|v| v.len()).unwrap_or(0);
    show!(out, "line writer", (before, after, finished));
    let mut limited = BufWriter::new(Limited { data: Vec::new(), room: 50 + x.rem_euclid(30) as usize, flushes: 0 });
    let first = limited.write_all(&bytes[..40]).map_err(|e| e.kind());
    let flushed = limited.flush().map_err(|e| e.kind());
    let second = limited.write_all(&bytes[40..2000.min(bytes.len())]).map_err(|e| e.kind());
    let failed = limited.flush().map_err(|e| (e.kind(), e.to_string()));
    let (inner, leftover) = limited.into_parts();
    show!(out, "limited", (first, flushed, second, failed, inner.data.len(), inner.flushes, leftover.map(|l| l.len()).map_err(|_| "panicked")));
    let mut slice_target = [0u8; 16];
    let mut slot = &mut slice_target[..];
    let fits = slot.write(b"0123456789").unwrap_or(0);
    let partial = slot.write(b"abcdefghij").unwrap_or(0);
    let full = slot.write_all(b"z").map_err(|e| e.kind());
    show!(out, "slice writer", (fits, partial, full, String::from_utf8_lossy(&slice_target)));
    let mut cursor_writer = Cursor::new(vec![b'.'; 10]);
    cursor_writer.set_position(8);
    cursor_writer.write_all(b"grow").unwrap_or(());
    cursor_writer.seek(SeekFrom::Start(2)).unwrap_or(0);
    write!(cursor_writer, "{:03}", x.rem_euclid(1000)).unwrap_or(());
    let mut fixed = Cursor::new([0u8; 4]);
    let overflow = fixed.write_all(b"12345").map_err(|e| e.kind());
    show!(out, "cursor writer", (String::from_utf8_lossy(cursor_writer.get_ref()), cursor_writer.position(), overflow, fixed.into_inner()));
    let copied = io::copy(&mut Slow { inner: bytes, step: 11, calls: 0 }, &mut io::sink()).unwrap_or(0);
    let mut sink_text = Vec::new();
    let to_vec = io::copy(&mut bytes.take(100), &mut sink_text).unwrap_or(0);
    let read_string = io::read_to_string(&bytes[..50.min(bytes.len())]).map(|s| s.len()).map_err(|e| e.kind());
    let invalid = io::read_to_string(&[0xffu8, 0xfe][..]).map_err(|e| (e.kind(), e.to_string()));
    show!(out, "copy", (copied, to_vec, sink_text.len(), read_string, invalid));
    out
}
