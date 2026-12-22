use std::net::{TcpStream, ToSocketAddrs, UdpSocket};

pub fn run(way: i32) -> String {
    let reached = match way {
        0 => TcpStream::connect("127.0.0.1:9").is_ok(),
        1 => UdpSocket::bind("127.0.0.1:0").is_ok(),
        _ => "localhost:80".to_socket_addrs().is_ok(),
    };
    reached.to_string()
}
