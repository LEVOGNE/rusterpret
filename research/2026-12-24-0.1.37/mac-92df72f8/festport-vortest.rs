#[test]
fn mac_fixed_port_preflight() {
    let _hold=std::net::TcpListener::bind("127.0.0.1:20918").unwrap();
    let live=Live::folder_with("probe", &[("index.rs","pub fn run() -> String {String::new()}")], &["--port","20919"]);
    assert!(live.address.ends_with(":20919"));
    eprintln!("parent={} child={}",std::process::id(),live.child.id());
}
