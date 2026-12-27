import os, subprocess, tempfile, select, http.client, json, time, signal
from pathlib import Path
d = Path(os.environ["D"])
work = d/"product"
work.mkdir(exist_ok=True)
raw = d/"raw"
token = "local-fixture-token"
special = "the file is a named pipe, a socket or a device and no file the compiler can read"
port = 23921
tmp = Path(tempfile.mkdtemp(prefix="rusterpret-mac44-product-", dir="/var/tmp"))
(d/"product-var-root").write_text(str(tmp))
env = dict(os.environ, RUSTUP_TOOLCHAIN="nightly-2026-11-14", RUSTERPRET_TOKEN=token,
           TMPDIR=str(tmp), CARGO_HOME=str(work/"cargo-home"))
for key in list(env):
    if key.startswith("CARGO_") and key != "CARGO_HOME":
        del env[key]
def put(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(data)
def cargo(case, site):
    args = ["cargo","run","--offline","--color","never","--message-format=json","--target-dir",str(work/"native"/case)]
    p = subprocess.run(args,cwd=site,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=90)
    (raw/f"native-{case}.stdout").write_bytes(p.stdout)
    (raw/f"native-{case}.stderr").write_bytes(p.stderr)
    codes = []
    for line in p.stdout.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if isinstance(event,dict) and event.get("reason")=="compiler-message":
            msg=event["message"]
            if msg["level"]=="error":
                codes.append({"code": (msg["code"] or {}).get("code"),"message":msg["message"]})
    put(raw/f"native-{case}.json",json.dumps({"exit":p.returncode,"errors":codes},indent=2))
    return p
def fetch(binary, label, site, api, cache):
    name = f"{label}-{'api' if api else 'plain'}"
    args = [str(binary),"serve",str(site),"--port",str(port)]
    if api:
        args.append("--api")
    started = time.monotonic()
    with (raw/f"{name}.server.log").open("wb") as file:
        p = subprocess.Popen(args,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=file,
                             env=dict(env,RUSTERPRET_CACHE=str(cache)),cwd=site.parent,start_new_session=True)
        try:
            output=b""
            while f"http://127.0.0.1:{port}/".encode() not in output:
                if time.monotonic()-started>180 or not select.select([p.stdout],[],[],3)[0]:
                    if time.monotonic()-started>180:
                        raise TimeoutError(name)
                    continue
                chunk=os.read(p.stdout.fileno(),4096)
                if not chunk:
                    raise RuntimeError(f"{name} startup exit={p.poll()} {output!r}")
                output+=chunk
            file.write(output)
            conn=http.client.HTTPConnection("127.0.0.1",port,timeout=150)
            try:
                conn.request("GET","/")
                reply=conn.getresponse()
                data=reply.read()
                result={"status":reply.status,"headers":reply.getheaders(),"seconds":round(time.monotonic()-started,3)}
            finally:
                conn.close()
            (raw/f"{name}.body").write_bytes(data)
            put(raw/f"{name}.http.json",json.dumps(result,indent=2))
            return result["status"], {key.lower():value for key,value in result["headers"]}.get("x-rusterpret-error-kind"),data.decode()
        finally:
            if p.poll() is None:
                os.killpg(p.pid,signal.SIGTERM)
                try:
                    p.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(p.pid,signal.SIGKILL)
                    p.wait(timeout=10)
            p.stdout.close()
            p.stdin.close()
def project(case):
    site = work/case/"site"
    put(site/"Cargo.toml",'[package]\nname = "candidate_test"\nversion = "0.1.0"\nedition = "2024"\n[lib]\npath = "index.rs"\n')
    put(site/"index.rs","pub fn run() -> i32 { 42 }\n")
    put(site/"src/main.rs",'fn main() { println!("{}", candidate_test::run()); }\n')
    return site
control=project("control")
above=project("above")
special_site=project("special")
unnamed=project("unnamed")
put(above.parent/"Cargo.toml",'cargo-features = ["profile-rustflags"]\n[package]\nname = "parent_package"\nversion = "0.1.0"\nedition = "2024"\n[profile.release]\nrustflags = ["-C", "opt-level=2"]\n')
put(above.parent/"src/lib.rs","")
put(special_site/"mylib/Cargo.toml",'[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n')
put(special_site/"mylib/src/lib.rs",f'compile_error!("{special}");\npub fn value() -> i32 {{ 42 }}\n')
with (special_site/"Cargo.toml").open("a") as f:
    f.write('[dependencies]\nmylib = { path = "mylib" }\n')
put(special_site/"index.rs","pub fn run() -> i32 { mylib::value() }\n")
put(unnamed.parent/"Cargo.toml",'[workspace]\nmembers = []\nresolver = "3"\n')
assert cargo("control",control).returncode == 0
run=cargo("above",above)
assert run.returncode == 0 and run.stdout.endswith(b"42\n")
run=cargo("special",special_site)
assert run.returncode == 101 and special.encode() in run.stdout
run=cargo("unnamed",unnamed)
assert run.returncode == 101 and b"believes it's in a workspace" in run.stderr
for mode in ("locked","unlocked"):
    binary=d/mode/"bin/rusterpret"
    cache=work/mode/"cache"
    for api in (False, True):
        status, kind, body=fetch(binary,f"{mode}-control",control,api,cache)
        assert status==200 and body.strip()=="42", (status,kind,body)
        status, kind, body=fetch(binary,f"{mode}-above",above,api,cache)
        assert (status,kind)==(501,"unsupported") and "asks for an unstable feature of cargo" in body, (status,kind,body)
        status, kind, body=fetch(binary,f"{mode}-special",special_site,api,cache)
        assert (status,kind)==(500,"diagnostic") and special in body, (status,kind,body)
    status,kind,body=fetch(binary,f"{mode}-unnamed",unnamed,False,cache)
    assert (status,kind)==(500,"diagnostic") and "a workspace that does not name the project" in body,(status,kind,body)
folder=work/"k4"/"workspace"
put(folder/"Cargo.toml", '[workspace]\nmembers = []\nresolver = "3"\n')
(folder/"cache").mkdir()
link=folder.parent/"link"
link.symlink_to(folder/"cache",target_is_directory=True)
binary=d/"locked/bin/rusterpret"
for label, cache in (("direct",folder/"cache"), ("symlink",link)):
    status,kind,body=fetch(binary,f"k4-{label}",control,False,cache)
    assert (status,kind)==(500,"diagnostic"),(status,kind,body)
    assert "Kind: cargo takes the copy of Cargo.toml for a member of a workspace. Set RUSTERPRET_CACHE to a folder outside every Cargo project." in body
    assert "the private copy of Cargo.toml lies in the cache folder" in body
print("PASS: 16 requests and 4 native cargo runs")
