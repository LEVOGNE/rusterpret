
#[test]
fn mac_fixed_port_preflight() {
    let _hold=std::net::TcpListener::bind("127.0.0.1:23498").unwrap();
    let live=Live::folder_with("probe", &[("index.rs","pub fn run() -> String {String::new()}")], &["--port","23499"]);
    assert!(live.address.ends_with(":23499"));
    eprintln!("parent={} child={}",std::process::id(),live.child.id());
}

#[test]
fn ordinary_f16()
{
    for (spelling, through) in [("missing", "missing/../")] {
        for (way, options) in Fold::BOTH {
            let name = format!("include-home-inward-{spelling}-{way}");
            let project = Tangle::project(&name, "\n[dependencies]\na = { path = \"a\" }\n", None);
            let place = project.home.join("config.toml");
            let kept = fs::read_to_string(&place).expect("the configuration of the test");
            let inward = format!("{}/{through}inward.toml", project.site.display());
            fs::write(&place, format!("include = [{inward:?}]\n{kept}"))
                .expect("the configuration");
            Live::put(
                &project.site.join("inward.toml"),
                b"[build]\nrustflags = [\"--cfg\", \"probe\"]\n",
            );
            let live = project.serve(options, &Project::TOKEN);
            let reply = live.get("/");
            let native = project.native();
            eprintln!("{way} HTTP {} {:?} Cargo {:?}",reply.status,reply.body,native);
            assert_eq!(native,reply.body);
            assert_eq!(
                (reply.status, reply.body.as_str()),
                (200, "1"),
                "{name}\n{}",
                live.told()
            );
        }
    }
}

#[test]
fn ordinary_relative(){
    let relative = Mistaken::project("mistaken-crates-relative");
    let mut set = Project::TOKEN.to_vec();
    set.push(("CARGO_HOME", "../site/../cargo-home"));
    let beside = relative.serve(&["--api"], &set);
    let raw = beside
        .api("run", r#"{"page":"/","arguments":{"x":2}}"#)
        .body;
    assert!(
        raw.contains("<cargo-home>/vendor/") && !raw.contains(&relative.home.display().to_string()),
        "a cargo home that is set by a relative path is named by the compiler with its whole path, and that is replaced too: {raw}"
    );

 eprintln!("relative ../site/../cargo-home matched registry location");
}
