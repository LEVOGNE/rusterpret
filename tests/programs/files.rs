use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{symlink, DirBuilderExt, DirEntryExt, MetadataExt, OpenOptionsExt, PermissionsExt};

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
        21 => {
            let mut file = File::create(at("empty.txt"))?;
            file.flush()?;
            let data = fs::metadata(at("empty.txt"))?;
            format!("{} {:?}", data.len(), fs::read_to_string(at("empty.txt"))?)
        }
        22 => {
            fs::create_dir_all(at("list/inner"))?;
            fs::write(at("list/a.txt"), "eins")?;
            fs::write(at("list/b.bin"), [0u8; 300])?;
            let link = told(symlink("a.txt", at("list/link")));
            let dangling = told(symlink("nowhere", at("list/dangling")));
            let mut sorted = Vec::new();
            for entry in fs::read_dir(at("list"))? {
                let entry = entry?;
                let kind = entry.file_type()?;
                let data = entry.metadata()?;
                sorted.push(format!(
                    "{}:{}{}{}:{}:{}:{}",
                    entry.file_name().to_string_lossy(),
                    kind.is_dir() as u8,
                    kind.is_file() as u8,
                    kind.is_symlink() as u8,
                    if kind.is_file() { data.len() } else { 0 },
                    entry.ino() == data.ino(),
                    entry.path().display()
                ));
            }
            sorted.sort();
            format!("{link} {dangling} sorted {}", sorted.join(" "))
        }
        23 => {
            fs::create_dir_all(at("many"))?;
            fs::create_dir_all(at("none"))?;
            for number in 0..120 {
                fs::write(at(&format!("many/{number:03}.txt")), number.to_string())?;
            }
            let (mut count, mut total, mut sorted) = (0, 0, Vec::new());
            for entry in fs::read_dir(at("many"))? {
                let entry = entry?;
                count += 1;
                total += entry.metadata()?.len();
                sorted.push(entry.file_name());
            }
            sorted.sort();
            fs::write(at("plain.txt"), "x")?;
            let first_two = fs::read_dir(at("many"))?.take(2).count();
            [
                format!("{count} {total} {first_two}"),
                format!("sorted {:?} {:?}", sorted.first(), sorted.last()),
                format!("{}", fs::read_dir(at("none"))?.count()),
                told(fs::read_dir(at("missing")).map(|_| ())),
                told(fs::read_dir(at("plain.txt")).map(|_| ())),
                told(fs::read_dir("").map(|_| ())),
            ]
            .join(" | ")
        }
        24 => {
            let data: Vec<u8> = (0..5000u32).map(|i| (i % 253) as u8).collect();
            fs::write(at("source.bin"), &data)?;
            fs::set_permissions(at("source.bin"), fs::Permissions::from_mode(0o640))?;
            fs::write(at("long.bin"), [1u8; 9000])?;
            let fresh = told(fs::copy(at("source.bin"), at("copy.bin")));
            let over = told(fs::copy(at("source.bin"), at("long.bin")));
            let back = fs::read(at("long.bin"))? == data;
            let mode = fs::metadata(at("long.bin"))?.permissions().mode() & 0o7777;
            fs::write(at("empty.txt"), "")?;
            let empty = told(fs::copy(at("empty.txt"), at("empty-copy.txt")));
            let missing = told(fs::copy(at("missing"), at("x")));
            fs::create_dir_all(at("dir"))?;
            let onto = told(fs::copy(at("source.bin"), at("dir")));
            let from_folder = told(fs::copy(at("dir"), at("y")));
            let itself = told(fs::copy(at("copy.bin"), at("copy.bin")));
            let after = fs::metadata(at("copy.bin"))?.len();
            let big = vec![7u8; 1_300_000];
            fs::write(at("big.bin"), &big)?;
            let large = told(fs::copy(at("big.bin"), at("big-copy.bin")));
            let same = fs::read(at("big-copy.bin"))? == big;
            format!("{fresh} {over} {back} {mode:o} {empty} {missing} {onto} {from_folder} {itself} {after} {large} {same}")
        }
        25 => {
            let here = std::env::current_dir()?;
            fs::create_dir_all(at("c/d"))?;
            fs::write(at("c/d/file.txt"), "x")?;
            let _ = fs::remove_file(at("c/up"));
            symlink("d", at("c/up"))?;
            let _ = fs::remove_file(at("c/link"));
            symlink("d/file.txt", at("c/link"))?;
            let shown = |path: &str| {
                told(fs::canonicalize(path).map(|real| match real.strip_prefix(&here) {
                    Ok(inner) => inner.display().to_string(),
                    Err(_) => real.display().to_string(),
                }))
            };
            let absolute = std::path::absolute("x/../y")?;
            [
                shown(&at("c/./d/../d/file.txt")),
                shown(&at("c/up/file.txt")),
                shown(&at("c/up")),
                shown(&at("c/d/")),
                shown(&at("missing")),
                shown(&at("c/d/file.txt/x")),
                shown(&at("c/d/file.txt/")),
                shown(&at("c/d/file.txt//")),
                shown(&at("c/d/file.txt/.")),
                shown(&at("c/d/file.txt/..")),
                shown(&at("c/d/file.txt/./../")),
                shown(&at("c/d/file.txt/../file.txt")),
                shown(&at("c/d/file.txt/./x")),
                shown(&at("c/d/file.txt/../x")),
                shown(&at("c/link/")),
                shown(&at("c/link/..")),
                shown(&at("c/d/missing/..")),
                shown(""),
                format!("{} {}", here.is_absolute(), fs::canonicalize(".")? == here),
                format!("{:?}", absolute.strip_prefix(&here)),
                fs::read_to_string(here.join(at("c/d/file.txt")))?,
            ]
            .join(" | ")
        }
        26 => {
            fs::write(at("perm.txt"), "x")?;
            fs::set_permissions(at("perm.txt"), fs::Permissions::from_mode(0o444))?;
            let read_only = fs::metadata(at("perm.txt"))?.permissions();
            let denied = told(OpenOptions::new().write(true).open(at("perm.txt")).map(|_| ()));
            let mut permissions = read_only.clone();
            #[allow(clippy::permissions_set_readonly_false)]
            permissions.set_readonly(false);
            fs::set_permissions(at("perm.txt"), permissions)?;
            let writable = fs::metadata(at("perm.txt"))?.permissions().mode() & 0o7777;
            let file = File::open(at("perm.txt"))?;
            let through = told(file.set_permissions(fs::Permissions::from_mode(0o600)));
            let by_handle = fs::metadata(at("perm.txt"))?.permissions().mode() & 0o7777;
            let missing = told(fs::set_permissions(at("missing"), fs::Permissions::from_mode(0o600)));
            fs::create_dir_all(at("closed"))?;
            fs::set_permissions(at("closed"), fs::Permissions::from_mode(0o700))?;
            let folder = fs::metadata(at("closed"))?.permissions().mode() & 0o7777;
            format!(
                "{:o} {} {denied} {writable:o} {through} {by_handle:o} {missing} {folder:o}",
                read_only.mode() & 0o7777,
                read_only.readonly()
            )
        }
        27 => {
            fs::create_dir_all(at("l/sub"))?;
            fs::write(at("l/target.txt"), "ziel")?;
            for name in ["l/link", "l/dangling", "l/folder", "l/sub/up", "l/hard.txt", "l/nothing.txt"] {
                let _ = fs::remove_file(at(name));
            }
            let made = told(symlink("target.txt", at("l/link")));
            let again = told(symlink("target.txt", at("l/link")));
            symlink("nothing.txt", at("l/dangling"))?;
            symlink("sub", at("l/folder"))?;
            symlink("../target.txt", at("l/sub/up"))?;
            let kind = fs::symlink_metadata(at("l/link"))?.file_type();
            let followed = fs::metadata(at("l/link"))?;
            let folder = (
                fs::symlink_metadata(at("l/folder"))?.is_dir(),
                fs::metadata(at("l/folder"))?.is_dir(),
                fs::read_dir(at("l/folder"))?.count(),
            );
            let dangling = format!(
                "{} {} {} {}",
                told(fs::metadata(at("l/dangling")).map(|data| data.len())),
                fs::symlink_metadata(at("l/dangling"))?.file_type().is_symlink(),
                std::path::Path::new(&at("l/dangling")).exists(),
                std::path::Path::new(&at("l/dangling")).is_symlink()
            );
            let links = [
                told(fs::read_link(at("l/link"))),
                told(fs::read_link(at("l/sub/up"))),
                told(fs::read_link(at("l/target.txt"))),
                told(fs::read_link(at("l/none"))),
            ]
            .join(" ");
            let through = fs::read_to_string(at("l/sub/up"))?;
            fs::hard_link(at("l/target.txt"), at("l/hard.txt"))?;
            let count = fs::metadata(at("l/target.txt"))?.nlink();
            fs::write(at("l/hard.txt"), "neu")?;
            let shared = fs::read_to_string(at("l/target.txt"))?;
            let hard_again = told(fs::hard_link(at("l/target.txt"), at("l/hard.txt")));
            let hard_missing = told(fs::hard_link(at("l/none"), at("l/other.txt")));
            fs::write(at("l/dangling"), "jetzt")?;
            let created = fs::read_to_string(at("l/nothing.txt"))?;
            fs::remove_file(at("l/link"))?;
            let kept = fs::read_to_string(at("l/target.txt"))?;
            format!(
                "{made} {again} {} {} {} {folder:?} {dangling} {links} {through} {count} {shared} {hard_again} {hard_missing} {created} {kept}",
                kind.is_symlink(),
                followed.is_file(),
                followed.len()
            )
        }
        28 => {
            fs::create_dir_all(at("tree/a/b/c"))?;
            fs::create_dir_all(at("kept/folder"))?;
            fs::write(at("kept/file.txt"), "bleibt")?;
            fs::write(at("tree/top.txt"), "x")?;
            fs::write(at("tree/a/b/c/deep.txt"), "y")?;
            let _ = symlink("../../kept/file.txt", at("tree/a/to-file"));
            let _ = symlink("../kept/folder", at("tree/to-folder"));
            let _ = symlink("kept/folder", at("only-link"));
            fs::write(at("plain.txt"), "z")?;
            let tree = told(fs::remove_dir_all(at("tree")));
            let link = told(fs::remove_dir_all(at("only-link")));
            let missing = told(fs::remove_dir_all(at("missing")));
            let file = told(fs::remove_dir_all(at("plain.txt")));
            format!(
                "{tree} {link} {missing} {file} {} {} {} {}",
                std::path::Path::new(&at("tree")).exists(),
                std::path::Path::new(&at("only-link")).is_symlink(),
                fs::read_to_string(at("kept/file.txt"))?,
                fs::metadata(at("kept/folder"))?.is_dir()
            )
        }
        29 => {
            let mut told_entries = Vec::new();
            for (name, replaced) in [("a", false), ("b", true)] {
                let (start, moved) = (at(name), at(&format!("{name}-neu")));
                for folder in [&start, &moved] {
                    let _ = fs::remove_file(format!("{folder}/probe"));
                    let _ = fs::remove_dir(folder);
                }
                fs::create_dir(&start)?;
                fs::write(format!("{start}/probe"), "eins")?;
                let entry = fs::read_dir(&start)?.next().expect("one entry")?;
                fs::rename(&start, &moved)?;
                if replaced {
                    fs::create_dir(&start)?;
                    fs::write(format!("{start}/probe"), "anderer Inhalt")?;
                }
                let by_entry = told(entry.metadata().map(|data| data.len()));
                let kind = told(entry.file_type().map(|kind| kind.is_file()));
                let by_path = told(fs::metadata(entry.path()).map(|data| data.len()));
                told_entries.push(format!("{name}: {by_entry} {kind} {by_path}"));
            }
            told_entries.join(" | ")
        }
        30 => {
            fs::create_dir_all(at("links"))?;
            fs::write(at("links/file.txt"), "f")?;
            let _ = symlink("file.txt", at("links/to-file"));
            let _ = symlink("missing", at("links/dangling"));
            let _ = symlink(".", at("links/to-self"));
            let listed = |path: &str| told(fs::read_dir(path).map(|entries| entries.count()));
            let mut removed = Vec::new();
            for name in ["to-file", "dangling", "to-self", "file.txt"] {
                let path = at(&format!("links/{name}"));
                let result = match fs::read_dir(&path) {
                    Ok(_) => String::from("folder"),
                    Err(error) => format!("{:?} {:?}", error.kind(), error.raw_os_error()),
                };
                removed.push(format!("{name}: {result}"));
            }
            format!(
                "{} {} {} | {}",
                listed(&at("links/to-file")),
                listed(&at("links/dangling")),
                listed(&at("links/to-self")),
                removed.join(" ")
            )
        }
        32 => {
            let here = std::env::current_dir()?;
            let _ = fs::set_permissions(at("x"), fs::Permissions::from_mode(0o755));
            for name in ["x", "k"] {
                let _ = fs::remove_dir_all(at(name));
            }
            fs::create_dir_all(at("x/offen"))?;
            fs::write(at("x/offen/datei.txt"), "durch")?;
            fs::set_permissions(at("x"), fs::Permissions::from_mode(0o311))?;
            let searched = [
                told(fs::read_to_string(at("x/offen/datei.txt"))),
                told(fs::read_dir(at("x")).map(|entries| entries.count())),
                told(fs::metadata(at("x/offen")).map(|data| data.is_dir())),
            ]
            .join(" ");
            fs::set_permissions(at("x"), fs::Permissions::from_mode(0o755))?;
            fs::create_dir_all(at("k/tief"))?;
            fs::write(at("k/tief/z.txt"), "z")?;
            symlink("tief", at("k/eins"))?;
            symlink("eins/z.txt", at("k/zwei"))?;
            symlink("schleife", at("k/schleife"))?;
            symlink("tief/", at("k/schraeg"))?;
            symlink("tief/z.txt", at("k/drei"))?;
            symlink("tief/neu.txt", at("k/vier"))?;
            let links = [
                told(fs::read_to_string(at("k/zwei"))),
                told(fs::metadata(at("k/schleife")).map(|_| ())),
                told(fs::symlink_metadata(at("k/schleife")).map(|data| data.file_type().is_symlink())),
                told(fs::read_to_string(at("k/schleife"))),
                told(fs::read_dir(at("k/schraeg")).map(|entries| entries.count())),
                told(fs::metadata(at("k/eins/")).map(|data| data.is_dir())),
                told(fs::symlink_metadata(at("k/eins/")).map(|data| data.is_dir())),
                told(fs::read_link(at("k/eins/"))),
                told(fs::remove_file(at("k/eins/"))),
                told(fs::remove_dir(at("k/eins"))),
                told(fs::read_to_string(at("k/tief/z.txt/"))),
                told(fs::remove_dir(at("k/eins/"))),
                told(fs::rename(at("k/zwei/"), at("k/x"))),
                told(fs::create_dir(at("k/eins/"))),
                told(symlink("t", at("k/neu/"))),
                told(fs::hard_link(at("k/tief/z.txt"), at("k/hart/"))),
                told(fs::remove_file(at("k/tief/"))),
                told(fs::rename(at("k/tief/z.txt"), at("k/z/"))),
                told(fs::rename(at("k/tief/z.txt/"), at("k/z"))),
            ]
            .join(" ");
            fs::set_permissions(at("k/drei"), fs::Permissions::from_mode(0o600))?;
            let target = fs::symlink_metadata(at("k/tief/z.txt"))?.mode() & 0o777;
            let link = fs::symlink_metadata(at("k/drei"))?.file_type().is_symlink();
            fs::DirBuilder::new().mode(0o750).create(at("k/eins/neu"))?;
            let made = fs::symlink_metadata(at("k/tief/neu"))?.mode() & 0o777;
            fs::write(at("k/vier"), "neu")?;
            let created = fs::read_to_string(at("k/tief/neu.txt"))?;
            fs::write(at("k/a.txt"), "a")?;
            let moved = told(fs::rename(at("k/a.txt"), at("k/eins/b.txt")));
            let found = fs::read_to_string(at("k/tief/b.txt"))?;
            let hard = told(fs::hard_link(at("k/eins/b.txt"), at("k/eins/c.txt")));
            let count = fs::metadata(at("k/tief/b.txt"))?.nlink();
            let name = here.file_name().map(|name| name.to_owned()).unwrap_or_default();
            let round = here.join("..").join(&name).join(at("k/tief/z.txt"));
            let around = told(fs::read_to_string(&round));
            let real = told(fs::canonicalize(at("k/zwei")).map(|real| {
                real.strip_prefix(&here)
                    .map(|inner| inner.display().to_string())
                    .unwrap_or_default()
            }));
            let up = told(fs::canonicalize(at("k/eins/..")).map(|real| real == here.join(&folder).join("k")));
            let mut listed: Vec<String> = fs::read_dir(at("k/eins"))?
                .map(|entry| {
                    entry.and_then(|entry| {
                        let data = entry.metadata()?;
                        Ok(format!("{}:{}", entry.file_name().to_string_lossy(), data.is_dir()))
                    })
                })
                .collect::<io::Result<_>>()?;
            listed.sort();
            format!(
                "{searched} | {links} | {target:o} {link} {made:o} {created} {moved} {found} {hard} {count} {around} {real} {up} {listed:?}"
            )
        }
        33 => {
            use std::time::{Duration, UNIX_EPOCH};
            let here = std::env::current_dir()?;
            let _ = fs::remove_dir_all(at("t"));
            fs::create_dir_all(at("t/unter"))?;
            fs::write(at("t/zeit.txt"), "z")?;
            fs::write(at("t/unter/innen.txt"), "innen")?;
            let file = OpenOptions::new().write(true).open(at("t/zeit.txt"))?;
            let first = UNIX_EPOCH + Duration::new(1_000_000_000, 123_456_789);
            let second = UNIX_EPOCH + Duration::new(1_500_000_000, 987_654_321);
            let early = UNIX_EPOCH - Duration::new(31_536_000, 500);
            let times = |path: &str| -> io::Result<String> {
                let data = fs::metadata(path)?;
                Ok(format!("{:?} {:?}", data.accessed()?, data.modified()?))
            };
            file.set_times(fs::FileTimes::new().set_accessed(first).set_modified(second))?;
            let both = times(&at("t/zeit.txt"))?;
            file.set_modified(first)?;
            let modified = times(&at("t/zeit.txt"))?;
            let before = told(file.set_modified(early));
            let after_early = times(&at("t/zeit.txt"))?;
            let reading = File::open(at("t/zeit.txt"))?;
            let through = told(reading.set_times(fs::FileTimes::new().set_accessed(second)));
            let empty = told(file.set_times(fs::FileTimes::new()));
            let last = times(&at("t/zeit.txt"))?;
            let shown = |result: io::Result<std::path::PathBuf>| {
                told(result.map(|now| match now.strip_prefix(&here) {
                    Ok(inner) => inner.display().to_string(),
                    Err(_) => now.display().to_string(),
                }))
            };
            let working = [
                told(std::env::set_current_dir(at("t/unter"))),
                told(fs::read_to_string("innen.txt")),
                told(fs::read_to_string("../zeit.txt")),
                shown(std::env::current_dir()),
                shown(fs::canonicalize(".")),
                told(std::env::set_current_dir("innen.txt")),
                told(std::env::set_current_dir("fehlt")),
                told(fs::write("neu.txt", "neu")),
                told(fs::read_dir(".").map(|entries| entries.count())),
                told(std::env::set_current_dir("..")),
                told(fs::read_to_string("unter/neu.txt")),
                told(std::env::set_current_dir(&here)),
                shown(std::env::current_dir()),
                told(fs::read_to_string(at("t/unter/neu.txt"))),
            ]
            .join(" ");
            format!("{both} | {modified} | {before} {after_early} | {through} {empty} {last} | {working}")
        }
        34 => {
            let fresh = || -> io::Result<()> {
                let _ = fs::remove_dir_all(at("w"));
                for name in ["w/d", "w/e"] {
                    fs::create_dir_all(at(name))?;
                }
                fs::write(at("w/f"), "x")?;
                for (target, name) in [("d", "ld"), ("e", "le"), ("f", "lf"), ("nichts", "lx")] {
                    symlink(target, at(&format!("w/{name}")))?;
                }
                Ok(())
            };
            let state = || -> io::Result<String> {
                let mut names = Vec::new();
                for entry in fs::read_dir(at("w"))? {
                    let entry = entry?;
                    let kind = entry.file_type()?;
                    let mark = match (kind.is_symlink(), kind.is_dir()) {
                        (true, _) => "l",
                        (false, true) => "d",
                        (false, false) => "f",
                    };
                    names.push(format!("{}:{mark}", entry.file_name().to_string_lossy()));
                }
                names.sort();
                Ok(names.join(","))
            };
            let w = |name: &str| at(&format!("w/{name}"));
            let named = |result: io::Result<std::path::PathBuf>| {
                told(result.map(|path| path.file_name().map(|name| name.to_owned())))
            };
            let calls: Vec<(&str, Box<dyn Fn() -> String>)> = vec![
                ("unlink f/", Box::new(|| told(fs::remove_file(w("f/"))))),
                ("unlink d/", Box::new(|| told(fs::remove_file(w("d/"))))),
                ("unlink ld/", Box::new(|| told(fs::remove_file(w("ld/"))))),
                ("unlink lf/", Box::new(|| told(fs::remove_file(w("lf/"))))),
                ("unlink x/", Box::new(|| told(fs::remove_file(w("x/"))))),
                ("rmdir f/", Box::new(|| told(fs::remove_dir(w("f/"))))),
                ("rmdir ld/", Box::new(|| told(fs::remove_dir(w("ld/"))))),
                ("rmdir le/", Box::new(|| told(fs::remove_dir(w("le/"))))),
                ("rmdir x/", Box::new(|| told(fs::remove_dir(w("x/"))))),
                ("mkdir f/", Box::new(|| told(fs::create_dir(w("f/"))))),
                ("mkdir ld/", Box::new(|| told(fs::create_dir(w("ld/"))))),
                ("mkdir lx/", Box::new(|| told(fs::create_dir(w("lx/"))))),
                ("mkdir n/", Box::new(|| told(fs::create_dir(w("n/"))))),
                ("symlink n/", Box::new(|| told(symlink("t", w("n/"))))),
                ("symlink f/", Box::new(|| told(symlink("t", w("f/"))))),
                ("link f n2/", Box::new(|| told(fs::hard_link(w("f"), w("n2/"))))),
                ("link f/ n3", Box::new(|| told(fs::hard_link(w("f/"), w("n3"))))),
                ("link lf/ n4", Box::new(|| told(fs::hard_link(w("lf/"), w("n4"))))),
                ("rename f/ g", Box::new(|| told(fs::rename(w("f/"), w("g"))))),
                ("rename f g/", Box::new(|| told(fs::rename(w("f"), w("g/"))))),
                ("rename lf/ g", Box::new(|| told(fs::rename(w("lf/"), w("g"))))),
                ("rename ld/ g", Box::new(|| told(fs::rename(w("ld/"), w("g"))))),
                ("rename le/ g", Box::new(|| told(fs::rename(w("le/"), w("g"))))),
                ("rename d e2/", Box::new(|| told(fs::rename(w("d"), w("e2/"))))),
                ("rename d le/", Box::new(|| told(fs::rename(w("d"), w("le/"))))),
                ("realpath f/", Box::new(|| named(fs::canonicalize(w("f/"))))),
                ("realpath lf/", Box::new(|| named(fs::canonicalize(w("lf/"))))),
                ("realpath x/", Box::new(|| named(fs::canonicalize(w("x/"))))),
                ("stat f/", Box::new(|| told(fs::metadata(w("f/")).map(|data| data.is_dir())))),
                ("lstat ld/", Box::new(|| told(fs::symlink_metadata(w("ld/")).map(|data| data.is_dir())))),
                ("lstat lf/", Box::new(|| told(fs::symlink_metadata(w("lf/")).map(|data| data.is_dir())))),
                ("readlink ld/", Box::new(|| told(fs::read_link(w("ld/"))))),
                ("chmod f/", Box::new(|| told(fs::set_permissions(w("f/"), fs::Permissions::from_mode(0o600))))),
                ("opendir f/", Box::new(|| told(fs::read_dir(w("f/")).map(|_| ())))),
                ("open f/", Box::new(|| told(fs::read(w("f/"))))),
                ("create n/", Box::new(|| told(fs::write(w("n/"), "x")))),
            ];
            let mut lines = Vec::new();
            for (name, call) in calls {
                fresh()?;
                let result = call();
                lines.push(format!("{name}: {result} [{}]", state()?));
            }
            lines.join(" | ")
        }
        _ => {
            let fresh = |name: &str| -> io::Result<()> {
                let _ = fs::remove_dir_all(at(name));
                fs::create_dir_all(at(&format!("{name}/x/tief")))?;
                fs::write(at(&format!("{name}/x/datei.txt")), name)
            };
            let mut told_cases = Vec::new();
            for (case, kept) in [("eine", 1), ("punkt", 2), ("ziel", 3), ("mehrere", 4)] {
                let _ = fs::remove_dir_all(at("alt"));
                fresh("sub")?;
                let held: Vec<fs::ReadDir> = match kept {
                    1 => vec![fs::read_dir(at("sub"))?],
                    2 => vec![fs::read_dir(&folder)?],
                    3 => vec![fs::read_dir(at("sub/x"))?],
                    _ => vec![fs::read_dir(at("sub"))?, fs::read_dir(at("sub/x"))?, fs::read_dir(&folder)?],
                };
                fs::rename(at("sub"), at("alt"))?;
                fresh("sub")?;
                let removed = told(fs::remove_dir_all(at("sub/x")));
                drop(held);
                told_cases.push(format!(
                    "{case}: {removed} sub/x {} alt/x {} {:?}",
                    std::path::Path::new(&at("sub/x")).exists(),
                    std::path::Path::new(&at("alt/x/tief")).exists(),
                    fs::read_to_string(at("alt/x/datei.txt")).ok()
                ));
            }
            told_cases.join(" | ")
        }
    })
}

pub fn run(x: i32) -> String {
    told(case(x))
}
