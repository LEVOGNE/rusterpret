from pathlib import Path
import tempfile, os, subprocess as sp, http.client, time
d=Path(__file__).parent
with tempfile.TemporaryDirectory(prefix="rusterpret-pwd-",dir="/var/tmp") as tmp:
    site=Path(tmp)/"site"
    site.mkdir()
    manifest='[package]\nname="probe"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n'
    (site/"Cargo.toml").write_text(manifest)
    (site/"index.rs").write_text('pub fn run() -> String { env!("PWD").to_string() }')
    print("Eingabe",site,"kanonisch",site.resolve(),"selbes Projekt",site.samefile(site.resolve()), flush=True)
    env=dict(os.environ, RUSTERPRET_CACHE=str(d/"alias-cache"), CARGO_HOME=str(d/"alias-cargo"),DYLD_INSERT_LIBRARIES=str(d/"ports.dylib"),RUSTUP_TOOLCHAIN="nightly-2026-11-14", RUSTERPRET_TETHER="1")
    env.pop("CARGO_BUILD_TARGET",None)
    with (d/"alias-stderr").open("w") as err:
        proc=sp.Popen([d/"build/debug/rusterpret","serve",site,"--port","20917"],cwd=site,env=env,stdin=sp.PIPE,stdout=sp.PIPE,stderr=err,text=True)
        try:
            for line in proc.stdout:
                if line.startswith("http://"): break
            else: raise RuntimeError("Start fehlgeschlagen")
            first=None
            for i in range(3):
                if i: (site/"Cargo.toml").write_text(manifest+f"# {i}\n")
                conn=http.client.HTTPConnection("127.0.0.1",20917,timeout=60)
                conn.request("GET","/")
                reply=conn.getresponse(); body=reply.read().decode();conn.close()
                kids=sp.check_output(["pgrep","-P",str(proc.pid)],text=True).split()
                print(i,reply.status,body,"Server",proc.pid,"Kinder",kids,flush=True)
                assert reply.status==200 and body==str(site.resolve()) and kids and (first is None or kids==first)
                first=kids
        finally:
            proc.stdin.close()
            try: proc.wait(timeout=10)
            except sp.TimeoutExpired: proc.terminate();proc.wait()
