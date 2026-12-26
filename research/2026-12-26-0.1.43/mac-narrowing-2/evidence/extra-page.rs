use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

fn told<T: std::fmt::Debug>(answer: io::Result<T>) -> String {
    match answer {
        Ok(value) => format!("Ok({value:?})"),
        Err(error) => format!("Err({:?}, errno={:?})", error.kind(), error.raw_os_error()),
    }
}

pub fn run(op: &str, id: &str) -> String {
    let root = Path::new(id);
    if op == "copy" {
        return told(fs::copy(root.join("source.bin"), root.join("copy.bin")));
    }
    let head = root.join("kette");
    let dir = if id.starts_with("double-") {
        head.join("innen")
    } else {
        head.clone()
    };
    let file = dir.join("datei.txt");
    match op {
        "read" => told(fs::read(&file)),
        "metadata" => told(fs::metadata(&file).map(|data| (data.is_file(), data.len()))),
        "read_dir" => told(fs::read_dir(&dir).and_then(|entries| {
            let mut names = entries.map(|entry| entry.map(|entry| entry.file_name()))
                .collect::<io::Result<Vec<_>>>()?;
            names.sort();
            Ok(names)
        })),
        "symlink_metadata" => told(fs::symlink_metadata(&head).map(|data| data.is_symlink())),
        "read_link" => told(fs::read_link(&head)),
        "open_write" => told(OpenOptions::new().write(true).truncate(true).open(&file)
            .and_then(|mut handle| handle.write_all(b"open changed\n"))),
        "fs_write" => told(fs::write(&file, b"write changed\n")),
        _ => unreachable!(),
    }
}
