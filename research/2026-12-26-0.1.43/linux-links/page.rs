use std::fs;

pub fn run() -> String {
    let mut out = String::new();
    for count in [39, 40, 41, 42] {
        let path = format!("chain-{count}/link-{count}");
        let read = fs::read(&path).map(|bytes| bytes.len());
        let data = fs::metadata(&path).map(|data| data.len());
        let real = fs::canonicalize(&path).map(|real| real.file_name().map(|name| name.to_owned()));
        let open = fs::OpenOptions::new().write(true).open(&path).map(|_| ());
        let inner = fs::read(format!("folder-{count}/inner.txt")).map(|bytes| bytes.len());
        let copied = fs::copy(&path, format!("copy-{count}.txt"));
        out.push_str(&format!("{count}: read {read:?} | metadata {data:?} | canonicalize {real:?} | open for writing {open:?} | through a folder {inner:?} | copy {copied:?}\n"));
    }
    let _ = fs::copy("with-attribute.txt", "attribute-copy.txt");
    out
}
