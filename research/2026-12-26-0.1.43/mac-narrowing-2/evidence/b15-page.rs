pub fn run(n: u32) -> String {
    let path = format!("chain-{n}/link-00");
    match std::fs::canonicalize(path) {
        Ok(value) => format!("Ok({value:?})"),
        Err(error) => format!("Err({:?}, errno={:?})", error.kind(), error.raw_os_error()),
    }
}
