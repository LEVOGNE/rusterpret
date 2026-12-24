from pathlib import Path
import tempfile, os, subprocess as sp, http.client, json
d=Path(__file__).parent.resolve()
with tempfile.TemporaryDirectory(prefix="rusterpret-f14-",dir="/var/tmp") as tmp:
    root=Path(tmp)
    for case in ("var","alias"):
        site=root/("projekt-"+case)
        site.mkdir()
        (site/"Cargo.toml").write_text('[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n[[bin]]\nname="probe"\npath="native.rs"\n')
        (site/"index.rs").write_text('pub fn run() -> String {option_env!("PWD").unwrap_or("-").to_string()}')
        (site/"native.rs").write_text('fn main(){println!("{}",probe::run())}')
        start=site
        if case=="alias":
            start=root/"lokaler-alias"
            start.symlink_to(site.name)
        env=dict(os.environ,PWD=str(start),RUSTERPRET_TETHER="1",RUSTUP_TOOLCHAIN="nightly-2026-11-14",CARGO_TARGET_DIR=str(d/("native-"+case)),RUSTERPRET_CACHE=str(d/"pwd-cache"),CARGO_HOME=str(d/"pwd-cargo"),DYLD_INSERT_LIBRARIES=str(d/"ports.dylib"))
        r=sp.run(["/bin/zsh","-c",'cd -L -- "$1" && pwd -L >&2 && exec cargo run --offline --quiet', "probe",str(start)],capture_output=True,env=env,text=True,check=True)
        with (d/("pwd-"+case+".stderr")).open("w") as err:
            proc=sp.Popen([d/"build/debug/rusterpret","serve",str(start),"--port","24577"],cwd=start,env=env,stdin=sp.PIPE,stdout=sp.PIPE,stderr=err,text=True)
            try:
                for line in proc.stdout:
                    if line.startswith("http://"): break
                else: raise RuntimeError("Serverstart")
                conn=http.client.HTTPConnection("127.0.0.1",24577,timeout=90)
                conn.request("GET","/")
                reply=conn.getresponse(); body=reply.read().decode();conn.close()
                print(json.dumps(dict(Fall=case,Start=str(start),pwd_L=r.stderr.strip(),physisch=str(start.resolve()),Cargo=r.stdout.rstrip("\n"),Exit=r.returncode,HTTP=reply.status,Antwort=body)),flush=True)
            finally:
                proc.stdin.close()
                try: proc.wait(timeout=10)
                except sp.TimeoutExpired: proc.terminate();proc.wait()
