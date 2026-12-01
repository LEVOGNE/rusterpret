use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const KEPT: i32 = 0o100000;

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
const KEPT: i32 = 0;

fn told<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("Ok({value:?})"),
        Err(error) => format!(
            "Err({:?}, {:?}, {error})",
            error.kind(),
            error.raw_os_error()
        ),
    }
}

fn case(x: i32) -> io::Result<String> {
    let folder = format!(".f{x}");
    let at = |name: &str| format!("{folder}/{name}");
    fs::create_dir_all(&folder)?;
    Ok(match x {
        0 => {
            fs::create_dir_all(at("a/b/c"))?;
            let made = fs::metadata(at("a/b/c"))?;
            let again = told(fs::create_dir(at("a/b")));
            format!("{} {} {again}", made.is_dir(), made.is_file())
        }
        1 => {
            fs::write(at("text.txt"), "Grüße, Rust\nzweite Zeile\n")?;
            let text = fs::read_to_string(at("text.txt"))?;
            let bytes = fs::read(at("text.txt"))?;
            format!("{text:?} {}", bytes.len())
        }
        2 => [
            told(fs::read_to_string(at("missing.txt"))),
            told(File::open(at("missing/inner.txt")).map(|_| ())),
            told(fs::metadata(at("missing.txt")).map(|data| data.len())),
            told(OpenOptions::new().write(true).open(at("missing.txt")).map(|_| ())),
            told(fs::write(at("missing/inner.txt"), "x")),
        ]
        .join(" | "),
        3 => {
            let first = told(File::create_new(at("once.txt")).map(|_| ()));
            let second = told(File::create_new(at("once.txt")).map(|_| ()));
            format!("{first} {second}")
        }
        4 => {
            for line in ["eins", "zwei", "drei"] {
                let mut file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(at("log.txt"))?;
                writeln!(file, "{line}")?;
            }
            fs::read_to_string(at("log.txt"))?
        }
        5 => {
            fs::write(at("old.txt"), "alt")?;
            fs::write(at("new.tmp"), "neu")?;
            fs::rename(at("new.tmp"), at("old.txt"))?;
            format!(
                "{} {}",
                fs::read_to_string(at("old.txt"))?,
                told(fs::read(at("new.tmp")))
            )
        }
        6 => {
            fs::create_dir_all(at("full/inner"))?;
            fs::write(at("full/file.txt"), "x")?;
            let full = told(fs::remove_dir(at("full")));
            let file = told(fs::remove_file(at("full/file.txt")));
            let inner = told(fs::remove_dir(at("full/inner")));
            let empty = told(fs::remove_dir(at("full")));
            let gone = told(fs::remove_file(at("full/file.txt")));
            let folder = told(fs::remove_file(&folder));
            format!("{full} {file} {inner} {empty} {gone} {folder}")
        }
        7 => {
            fs::write(at("data.bin"), [7u8; 1234])?;
            let data = fs::metadata(at("data.bin"))?;
            let folder = fs::metadata(&folder)?;
            let kind = fs::symlink_metadata(at("data.bin"))?.file_type();
            format!(
                "{} {} {} {} {} {} {}",
                data.len(),
                data.is_file(),
                folder.is_dir(),
                kind.is_file(),
                kind.is_symlink(),
                data.permissions().readonly(),
                data.modified()? >= std::time::UNIX_EPOCH
            )
        }
        8 => {
            let first = File::create(at("lock"))?;
            let second = File::open(at("lock"))?;
            first.lock()?;
            let blocked = format!("{:?}", second.try_lock());
            let shared_blocked = format!("{:?}", second.try_lock_shared());
            first.unlock()?;
            let free = format!("{:?}", second.try_lock());
            second.unlock()?;
            first.lock_shared()?;
            second.lock_shared()?;
            let exclusive = format!("{:?}", first.try_lock());
            second.unlock()?;
            let alone = format!("{:?}", first.try_lock());
            format!("{blocked} {shared_blocked} {free} {exclusive} {alone}")
        }
        9 => {
            let mut file = OpenOptions::new()
                .create(true)
                .truncate(true)
                .read(true)
                .write(true)
                .open(at("seek.txt"))?;
            file.write_all(b"hello world")?;
            file.seek(SeekFrom::Start(6))?;
            let mut word = String::new();
            file.read_to_string(&mut word)?;
            let end = file.seek(SeekFrom::End(-5))?;
            let position = file.stream_position()?;
            let back = told(file.seek(SeekFrom::Current(-100)));
            file.set_len(5)?;
            file.rewind()?;
            let mut rest = String::new();
            file.read_to_string(&mut rest)?;
            format!("{word} {end} {position} {back} {rest} {}", file.metadata()?.len())
        }
        10 => {
            let mut file = File::create(at("sync.txt"))?;
            file.write_all(b"fest")?;
            file.sync_data()?;
            file.sync_all()?;
            File::open(&folder)?.sync_all()?;
            fs::read_to_string(at("sync.txt"))?
        }
        11 => {
            let big: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
            fs::write(at("big.bin"), &big)?;
            let back = fs::read(at("big.bin"))?;
            let sum: u64 = back.iter().map(|byte| u64::from(*byte)).sum();
            format!("{} {sum} {}", back.len(), back == big)
        }
        12 => {
            let mut out = BufWriter::new(File::create(at("lines.txt"))?);
            for number in 1..=5 {
                writeln!(out, "Zeile {number}: {}", number * number)?;
            }
            out.flush()?;
            drop(out);
            let lines: Vec<String> = BufReader::new(File::open(at("lines.txt"))?)
                .lines()
                .collect::<io::Result<_>>()?;
            lines.join("/")
        }
        13 => {
            let mut handle = File::open(&folder)?;
            let mut text = String::new();
            told(handle.read_to_string(&mut text))
        }
        14 => {
            let file = File::create(at("twice.txt"))?;
            let mut copy = file.try_clone()?;
            let mut original = file;
            original.write_all(b"eins ")?;
            copy.write_all(b"zwei")?;
            drop(original);
            drop(copy);
            fs::read_to_string(at("twice.txt"))?
        }
        15 => {
            fs::write(at("truncate.txt"), "lang und länger")?;
            fs::write(at("truncate.txt"), "kurz")?;
            let read_only = told(File::open(at("truncate.txt")).and_then(|mut file| file.write(b"x")));
            format!("{} {read_only}", fs::read_to_string(at("truncate.txt"))?)
        }
        16 => {
            fs::write(at("a.txt"), "a")?;
            fs::create_dir_all(at("dir"))?;
            let onto_folder = told(fs::rename(at("a.txt"), at("dir")));
            let missing = told(fs::rename(at("nothing"), at("b.txt")));
            let nested = told(fs::rename(at("a.txt"), at("dir/a.txt")));
            format!("{onto_folder} {missing} {nested} {}", fs::read_to_string(at("dir/a.txt"))?)
        }
        17 => {
            let mut file = File::create(at("bytes.bin"))?;
            let written = file.write(&[0, 255, 10, 13])?;
            let mut back = Vec::new();
            File::open(at("bytes.bin"))?.read_to_end(&mut back)?;
            let empty = fs::read(at("bytes.bin")).map(|bytes| bytes.is_empty())?;
            let kept = OpenOptions::new()
                .read(true)
                .custom_flags(KEPT)
                .open(at("bytes.bin"))
                .map(|_| ());
            format!("{written} {back:?} {empty} {}", told(kept))
        }
        18 => {
            let not_text = fs::write(at("latin.txt"), [0xff, 0xfe, 0x41]);
            format!("{not_text:?} {}", told(fs::read_to_string(at("latin.txt"))))
        }
        19 => {
            fs::create_dir_all(at("d"))?;
            fs::write(at("d/../up.txt"), "hoch")?;
            fs::write(at("plain.txt"), "x")?;
            [
                told(fs::read_to_string(at("up.txt"))),
                told(fs::write(at("missing/../x.txt"), "x")),
                told(fs::read_to_string(at("plain.txt/"))),
                told(fs::write(at("plain.txt/../y.txt"), "y")),
                told(fs::read_to_string(at("./d/./../up.txt"))),
                told(fs::metadata(at("d/")).map(|data| data.is_dir())),
            ]
            .join(" | ")
        }
        20 => {
            fs::create_dir_all(at("inner"))?;
            fs::write(format!("{folder}/inner/../../{folder}/back.txt"), "zurück")?;
            fs::read_to_string(at("back.txt"))?
        }
        _ => {
            let mut file = File::create(at("empty.txt"))?;
            file.flush()?;
            let data = fs::metadata(at("empty.txt"))?;
            format!("{} {:?}", data.len(), fs::read_to_string(at("empty.txt"))?)
        }
    })
}

pub fn run(x: i32) -> String {
    told(case(x))
}
