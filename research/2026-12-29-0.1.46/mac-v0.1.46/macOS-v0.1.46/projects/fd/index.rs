pub fn run() -> String {
    let mut held = Vec::new();
    loop {
        match std::fs::File::open("index.rs") {
            Ok(file) => held.push(file),
            Err(error) => return format!("{} {:?}", held.len(), error.raw_os_error()),
        }
    }
}
