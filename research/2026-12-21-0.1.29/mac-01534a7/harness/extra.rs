#[test]
fn private_f5_cargo() {
    for (name, source, own, contents) in [
        ("include", "pub fn run() -> &'static str { include_str!(\"<toolchain>/own.txt\") }", "<toolchain>/own.txt", "F5-eigene-Datei"),
        ("module", "#[path=\"<toolchain>/own.rs\"] mod own; pub fn run() -> u32 { own::value() }", "<toolchain>/own.rs", "pub fn value() -> u32 { 731 }")
    ] {
        let native = Live::directory(&format!("f5-native-{name}"));
        for (file, data) in [
            ("Cargo.toml", "[package]\nname='f5probe'\nversion='0.1.0'\nedition='2024'\n[[bin]]\nname='f5probe'\npath='main.rs'\n"),
            ("main.rs","mod page; fn main(){print!(\"{}\",page::run())}"), ("page.rs",source),(own,contents)
        ] { Live::put(&native.join(file),data.as_bytes()); }
        let output = Command::new("cargo").args(["run","--offline","--quiet"]).current_dir(&native).env("CARGO_TARGET_DIR",native.join("target")).output().unwrap();
        assert!(output.status.success(), "{}",String::from_utf8_lossy(&output.stderr));
        for api in [false,true] {
            let label=format!("f5-{name}-{api}"); let files=[("index.rs",source),(own,contents)];
            let live=if api { Live::interface(&label,&files) } else { Live::folder(&label,&files) };
            let reply=live.get("/"); assert_eq!(reply.status,200); assert_eq!(reply.body.as_bytes(),output.stdout);
            println!("{name}\tapi={api}\tHTTP {}\tCargo={}\tHTTP-Body={}",reply.status,String::from_utf8_lossy(&output.stdout),reply.body);
        }
    }
}
