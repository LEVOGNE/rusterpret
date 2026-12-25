from pathlib import Path
import subprocess as sp, socket, time, os, json, shutil, http.client
d=Path(os.environ["TMPDIR"])
site=d/"eigenprojekt"
shutil.copytree(d/"repo/research/2026-12-25-exporter-choice/probe",site)
(site/"index.rs").write_text('pub fn run() -> String { format!("{} {} {}", a::use_it(), b::use_it(), m::pointer::<u8>()(std::hint::black_box(89))) }\n')
(site/"m/src/lib.rs").write_text('pub fn pointer<T: Into<u8> + Copy>() -> fn(T) -> u8 { |t| t.into() + std::hint::black_box(181) }\n')
(site/"src/main.rs").write_text('fn main(){ std::panic::set_hook(Box::new(|_| {})); println!("{}", std::panic::catch_unwind(page::run).unwrap_or_else(|_| "panic".into())); }\n')
manifest=site/"Cargo.toml"
base=manifest.read_text()
sp.run(["cargo","generate-lockfile","--offline"],cwd=site,check=True)
port=27976
env=dict(os.environ,DYLD_INSERT_LIBRARIES=str(d/"ports.dylib"),RUSTERPRET_TETHER="1")
with (d/"evidence/eigen-server").open("w") as log:
 p=sp.Popen([d/"build/debug/rusterpret","--port",str(port)],cwd=site,stdin=sp.PIPE,stdout=log,stderr=log,env=env)
 try:
  for _ in range(600):
   if p.poll() is not None: raise RuntimeError("Server vorzeitig beendet")
   if f"{p.pid} requested={port} actual={port} result=0" in (d/"evidence/binds.log").read_text().splitlines(): break
   time.sleep(.1)
  else: raise RuntimeError("Serverstart")
  for off in ("a","b","a"):
   manifest.write_text(base.replace("package.a",f"package.{off}"))
   native=sp.check_output(["cargo","run","--locked","--offline","--quiet","--target-dir",str(d/"eigen-native")],cwd=site,text=True)
   c=http.client.HTTPConnection("127.0.0.1",port,timeout=180); c.request("GET","/"); r=c.getresponse(); body=r.read().decode(); c.close()
   print(json.dumps(dict(pid=p.pid,profil_ohne_pruefung=off,cargo=native,http=r.status,antwort=body,gleich=(native.strip()==body.strip() if r.status==200 else r.status==500 and native=="panic\n"))),flush=True)
 finally:
  p.stdin.close(); p.wait(timeout=30)
