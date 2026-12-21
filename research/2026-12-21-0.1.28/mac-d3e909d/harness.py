from pathlib import Path
w=Path(__file__).resolve().parents[1]
common=r'''
fn audit_loopback(requested:u16)->std::io::Result<std::net::TcpListener>{
 use std::io::Write;
 let range=match requested {0=>23940..=23959,23940..=23959=>requested..=requested,
 _=>return Err(std::io::ErrorKind::PermissionDenied.into())};
 for port in range {
 match std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST,port)){
 Ok(listener)=>{
 let addr=listener.local_addr()?;
 assert_eq!(addr,std::net::SocketAddr::from(([127,0,0,1],port)));
 let line=format!("{} {} {}\n",std::process::id(),requested,addr);
 std::fs::OpenOptions::new().create(true).append(true).open("AUDITFILE")?.write_all(line.as_bytes())?;
 return Ok(listener)
 },
 Err(err) if requested==0 && err.kind()==std::io::ErrorKind::AddrInUse=>continue,
 Err(err)=>return Err(err)
 }
 }
 Err(std::io::ErrorKind::AddrInUse.into())
}
'''.replace('AUDITFILE',str(w/'data/listener.log'))
for file,old,new,count in [('src/main.rs','TcpListener::bind((Ipv4Addr::LOCALHOST, port))','audit_loopback(port)',1),('tests/acceptance.rs','TcpListener::bind("127.0.0.1:0")','audit_loopback(0)',2)]:
 p=w/'harness'/file
 s=p.read_text(); assert s.count(old)==count
 p.write_text(s.replace(old,new)+common)
p=w/'harness/tests/acceptance.rs'
with p.open('a') as f:f.write("""
#[test]
fn private_fixed_port_preflight(){
 let root=audit_loopback(23958).unwrap();
 let live=Live::folder_with("port-preflight",&[("index.rs","pub fn run()->i32{1}")],&["--port","23959"]);
 assert_eq!(live.address,"127.0.0.1:23959");
 println!("root={} child={}",std::process::id(),live.child.id());
 drop((root,live));
}
""")
