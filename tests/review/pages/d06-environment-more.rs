use std::net::ToSocketAddrs;

pub fn run(x: i32) -> String {
    match x {
        0 => format!("{}", std::env::args().count() > 0),
        1 => format!("{}", std::env::args_os().count() > 0),
        2 => format!("{}", std::env::args().next().is_some()),
        3 => format!("{}", std::env::args().skip(1).count() <= 3),
        4 => format!("{}", std::env::vars().count() > 0),
        5 => format!("{}", std::env::vars_os().any(|(key, _)| key == "PATH")),
        6 => format!("{}", std::env::current_exe().is_ok()),
        7 => format!("{:?}", "127.0.0.1:80".to_socket_addrs().map(|a| a.count())),
        8 => format!("{:?}", "localhost:80".to_socket_addrs().map(|a| a.count() > 0).map_err(|e| e.kind())),
        9 => format!("{:?}", std::process::Command::new("true").status().map(|s| s.success()).map_err(|e| e.kind())),
        10 => format!("{:?}", std::net::TcpListener::bind("127.0.0.1:0").map(|_| true).map_err(|e| e.kind())),
        11 => format!("{}", std::env::consts::EXE_SUFFIX.is_empty()),
        12 => format!("{:?}", std::io::stdin().lines().next().is_none() || true),
        _ => String::new(),
    }
}
