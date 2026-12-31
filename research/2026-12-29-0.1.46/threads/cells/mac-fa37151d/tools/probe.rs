use std::net::{TcpListener, UdpSocket};
use std::os::unix::net::UnixListener;
use std::process::Command;

fn main() {
    let child = std::env::args().nth(1).as_deref() == Some("child");
    let port = if child { 28279 } else { 28278 };
    let fixed = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let ephemeral = TcpListener::bind("127.0.0.1:0").unwrap();
    assert!((28260..=28279).contains(&ephemeral.local_addr().unwrap().port()));
    assert!(TcpListener::bind(("127.0.0.1", port)).is_err());
    assert!(TcpListener::bind("0.0.0.0:28277").is_err());
    assert!(TcpListener::bind("127.0.0.1:28280").is_err());
    assert!(UdpSocket::bind("127.0.0.1:28280").is_err());
    assert!(UnixListener::bind("../blocked.sock").is_err());
    let path = if child { "child.sock" } else { "parent.sock" };
    let _private = UnixListener::bind(path).unwrap();
    assert!(std::path::Path::new(path).exists());
    std::fs::remove_file(path).unwrap();
    println!("pid={} child={child} fixed={} assigned={} private Unix socket OK, forbidden and occupied rejected",
             std::process::id(), fixed.local_addr().unwrap(), ephemeral.local_addr().unwrap());
    if !child {
        let launcher = std::env::var("PROBE_LAUNCHER").unwrap();
        assert!(Command::new(launcher).env_remove("DYLD_INSERT_LIBRARIES").arg("child").status().unwrap().success());
        for command in ["rustc", "cargo"] {
            assert!(Command::new(command).arg("-vV").status().unwrap().success());
        }
    }
}
