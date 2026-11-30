use std::error::Error;
use std::io::{self, BufRead, BufReader, Cursor, ErrorKind, Read, Seek, SeekFrom, Write};

fn failing_write() -> io::Result<usize> {
    let mut small = [0u8; 4];
    let mut target = &mut small[..];
    target.write_all(b"too long for the buffer")?;
    Ok(1)
}
fn parse_line(line: &str) -> Result<i32, Box<dyn Error + Send + Sync>> {
    let value: i32 = line.trim().parse()?;
    if value < 0 {
        return Err(Box::new(io::Error::new(ErrorKind::InvalidData, format!("negative {value}"))));
    }
    Ok(value)
}
fn read_numbers(reader: impl BufRead) -> io::Result<Vec<i32>> {
    let mut out = Vec::new();
    for line in reader.lines() {
        let line = line?;
        out.push(parse_line(&line).map_err(|e| io::Error::other(e))?);
    }
    Ok(out)
}

pub fn run(x: i32) -> String {
    match x {
        0 => format!("{:?}", failing_write()),
        1 => format!("{}", failing_write().unwrap_err()),
        2 => {
            let error = io::Error::new(ErrorKind::NotFound, "custom not found");
            format!("{error} {error:?} {:?} {}", error.kind(), error.get_ref().is_some())
        }
        3 => {
            let error = io::Error::from(ErrorKind::PermissionDenied);
            format!("{error} {error:?} {:?}", error.raw_os_error())
        }
        4 => {
            let error = io::Error::from_raw_os_error(2);
            format!("{:?} {:?}", error.kind(), error.raw_os_error())
        }
        5 => {
            let error = io::Error::from_raw_os_error(2);
            format!("{error}")
        }
        6 => {
            let error = io::Error::from_raw_os_error(13);
            format!("{error:?}")
        }
        7 => format!("{:?}", read_numbers(Cursor::new("1\n2\n 3 \n"))),
        8 => format!("{:?}", read_numbers(Cursor::new("1\nx\n3\n")).map_err(|e| e.to_string())),
        9 => format!("{:?}", read_numbers(BufReader::with_capacity(3, &b"10\n-5\n"[..])).map_err(|e| (e.kind(), e.to_string()))),
        10 => {
            let mut cursor = Cursor::new(vec![1u8, 2, 3, 4, 5]);
            cursor.seek(SeekFrom::End(-2)).unwrap();
            let mut rest = Vec::new();
            cursor.read_to_end(&mut rest).unwrap();
            let past = cursor.seek(SeekFrom::Current(-100)).map_err(|e| e.to_string());
            let mut exact = [0u8; 3];
            let short = cursor.read_exact(&mut exact).map_err(|e| (e.kind(), e.to_string()));
            format!("{rest:?} {past:?} {short:?}")
        }
        11 => {
            let error = io::Error::other("wrapped text");
            let boxed: Box<dyn Error> = Box::new(error);
            let back = boxed.downcast::<io::Error>().map(|e| e.kind());
            format!("{back:?} {}", io::Error::last_os_error().raw_os_error().is_some())
        }
        12 => {
            let invalid = String::from_utf8(vec![b'a', 0xff]).unwrap_err();
            let reader = &[0xffu8, b'\n'][..];
            let line = reader.lines().next().map(|l| l.map_err(|e| (e.kind(), e.to_string())));
            format!("{invalid} {:?} {line:?}", invalid.utf8_error().valid_up_to())
        }
        13 => {
            let mut output = Vec::new();
            let mut writer = io::BufWriter::new(&mut output);
            writeln!(writer, "buffered {x}").unwrap();
            let inner = writer.into_inner().map(|v| v.len()).map_err(|e| e.to_string());
            format!("{inner:?}")
        }
        14 => {
            let error = io::Error::new(ErrorKind::TimedOut, parse_line("x").unwrap_err());
            format!("{error} | {error:?} | {:?}", error.source().map(|s| s.to_string()))
        }
        _ => String::new(),
    }
}
