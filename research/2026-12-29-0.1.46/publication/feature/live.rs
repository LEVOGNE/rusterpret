pub fn run(x: u64) -> String {
    if x == 1 {
        let mut n = 0u64;
        while n < 5_000_000 {
            n = n.wrapping_add(1);
        }
        return n.to_string();
    }
    let mut held = Vec::new();
    loop {
        match std::fs::File::open("live.rs") {
            Ok(file) => held.push(file),
            Err(error) => {
                let mut n = 0u64;
                while x == 2 && n < 5_000_000 {
                    n = n.wrapping_add(1);
                }
                return format!("{} {:?}", held.len(), error.raw_os_error());
            }
        }
    }
}
