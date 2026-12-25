use std::{env,fs,net::TcpListener,process::{Command,Stdio},time::Duration};
fn main() {
 let d=std::path::PathBuf::from(env::var("TMPDIR").unwrap());
 let _hold=TcpListener::bind("127.0.0.1:20638").unwrap();
 let mut child=Command::new(d.join("build/debug/rusterpret")).current_dir(d.join("fixed-site")).args(["--port","20639"]).stdin(Stdio::piped()).env("RUSTERPRET_TETHER","1").spawn().unwrap();
 let a=format!("{} requested=20638 actual=20638 result=0",std::process::id());
 let b=format!("{} requested=20639 actual=20639 result=0",child.id());
 let mut ok=false;
 for _ in 0..600 {let s=fs::read_to_string(d.join("evidence/binds.log")).unwrap_or_default();if s.lines().any(|l|l==a)&&s.lines().any(|l|l==b){ok=true;break}std::thread::sleep(Duration::from_millis(100));}
 drop(child.stdin.take()); let _=child.wait(); assert!(ok); println!("{}\n{}",a,b);
}
