use std::{env, net::TcpListener, process::Command};

fn main() {
    match env::args().nth(1).as_deref() {
        Some("child") => {
            let child = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = child.local_addr().unwrap().port();
            assert!((25220..=25239).contains(&port));
            println!("child bound assigned port {port}");
        }
        Some("proof") => {
            let parent = TcpListener::bind("127.0.0.1:25238").unwrap();
            assert_eq!(parent.local_addr().unwrap().port(), 25238);
            let child = Command::new(env::current_exe().unwrap()).arg("child").output().unwrap();
            assert!(child.status.success(), "{:?}", child);
            print!("{}", String::from_utf8(child.stdout).unwrap());
            println!("parent and child port proof passed");
        }
        _ => panic!("missing marker argument"),
    }
}
