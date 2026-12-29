use std::net::TcpListener;
use std::os::unix::net::UnixListener;

fn main() {
    let fixed = TcpListener::bind("127.0.0.1:27099").unwrap();
    let ephemeral = TcpListener::bind("127.0.0.1:0").unwrap();
    assert!(matches!(ephemeral.local_addr().unwrap().port(), 27080..=27098));
    assert!(TcpListener::bind("127.0.0.1:27099").is_err());
    let _private = UnixListener::bind("probe.sock").unwrap();
    std::fs::remove_file("probe.sock").unwrap();
    println!("fixed={}, assigned={}, private Unix socket OK, occupied rejected",
             fixed.local_addr().unwrap(), ephemeral.local_addr().unwrap());
}
