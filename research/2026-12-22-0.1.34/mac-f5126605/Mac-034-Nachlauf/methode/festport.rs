#[test]
fn mac_fixed_port_preflight() {
    let parent = TcpListener::bind("127.0.0.1:20618").unwrap();
    let live=Live::folder_with("preflight", &[("index.rs","pub fn run() -> i32 { 1 }")], &["--port","20619"]);
    assert_eq!(live.address,"127.0.0.1:20619");
    println!("parent={} child={}", std::process::id(), live.child.id());
    drop((live,parent));
}
