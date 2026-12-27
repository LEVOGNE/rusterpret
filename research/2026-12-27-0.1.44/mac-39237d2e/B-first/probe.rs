fn main() {
    if std::env::args().len() == 1 {
        assert!(std::process::Command::new(std::env::current_exe().unwrap())
            .arg("child").status().unwrap().success());
    } else {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!((25564..=25579).contains(&port));
        println!("child port={port}");
    }
}
