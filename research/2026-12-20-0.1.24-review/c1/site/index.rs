pub fn run(x: i32) -> String {
    match x {
        1 => atk_host::got().to_owned(),
        2 => String::from_utf8_lossy(atk_cmdline::got()).replace('\0', " "),
        3 => String::from_utf8_lossy(atk_environ::got()).replace('\0', " "),
        4 => atk_status::got().to_owned(),
        5 => String::from_utf8_lossy(atk_cwd::got()).into_owned(),
        _ => x.to_string(),
    }
}
