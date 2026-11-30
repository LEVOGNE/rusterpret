pub fn run(x: i32) -> String {
    if x == 0 { format!("{} arguments or more", std::env::args().count().min(1)) } else { format!("PATH is listed: {}", std::env::vars_os().any(|(key, _)| key == "PATH")) }
}
