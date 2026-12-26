from contextlib import contextmanager
import http.client
import json
import os
from pathlib import Path
import re
import secrets
import signal
import socket
import subprocess as sp
import time
from urllib.parse import urlencode

ROOT = Path(__file__).resolve().parent
REPO = ROOT / 'repo'
RUST = 'nightly-2026-11-14'
RAW = ROOT / 'raw'
BIN = ROOT / 'target/release/rusterpret'
START = int(os.environ['AZ5_PORT_FIRST'])
END = int(os.environ['AZ5_PORT_LAST'])
assert (START, END) == (26800, 26819)
ENV = dict(os.environ, RUSTUP_TOOLCHAIN=RUST, CARGO_HOME=str(ROOT/'cargo'),
           CARGO_TARGET_DIR=str(ROOT/'target'), RUSTERPRET_CACHE=str(ROOT/'cache'),
           TZ='UTC', LC_ALL='C', RUSTERPRET_TEST_SKIP='copy-staging,fifo,isolation-probe,fs-race')
for key in ('RUSTERPRET_TARGET', 'RUSTERPRET_SYSROOT', 'RUSTFLAGS', 'RUSTC_WRAPPER'):
    ENV.pop(key, None)
os.umask(0o022)
FIX = ROOT/('fixtures-'+os.environ.get('MAC43_RUN','main'))
FIX.mkdir(mode=0o700)
SRC = FIX/'source'
SRC.mkdir()

def scrub(s):
    return s.replace(str(FIX), '<fixtures>').replace(str(ROOT), '<work>')

def emit(group, **values):
    with (RAW/f'{group}.jsonl').open('a') as out:
        print(scrub(json.dumps(values, ensure_ascii=False)), file=out)

def exec_(args, folder, timeout=60):
    p = sp.run(args, cwd=folder, env=ENV, capture_output=True, text=True, timeout=timeout)
    return dict(exit=p.returncode, stdout=p.stdout, stderr=p.stderr)

def ports(phase):
    passed = True
    for port in range(START, END+1):
        p = exec_(['/usr/sbin/lsof','-nP','-a',f'-iTCP:{port}','-sTCP:LISTEN'], ROOT)
        with socket.socket() as sock:
            sock.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
            try:
                sock.bind(('127.0.0.1',port))
                bind = 'frei'
            except OSError as e:
                bind = str(e)
        emit('ports', phase=phase, port=port, lsof_exit=p['exit'], listener=bool(p['stdout']),
             loopback_bind=bind, stderr=p['stderr'])
        passed &= p['exit']==1 and not p['stdout'] and not p['stderr'] and bind=='frei'
    assert passed, phase

def pair_dir(label, api=False):
    base = FIX/label
    native = base/'native'
    site = base/('api' if api else 'http')
    for p in (native,site):
        p.mkdir(parents=True)
    return native,site

def compile_(name, source, main):
    f = SRC/(name+'.rs')
    f.write_text(source+'\n'+main+'\n')
    binary = SRC/name
    p=exec_(['rustc','+'+RUST,'--edition','2024','-O',f,'-o',binary], REPO)
    emit('native-build', name=name, **p)
    assert p['exit']==0, p
    return binary

def page(site,name,source):
    (site/f'{name}.rs').write_text(source)

def body(port,route,**query):
    url = '/'+route+('?' + urlencode(query) if query else '')
    c = http.client.HTTPConnection('127.0.0.1',port,timeout=60)
    try:
        c.request('GET',url)
        ans=c.getresponse()
        return dict(request=url,status=ans.status,body=ans.read().decode(),
                    prepared=ans.getheader('x-rusterpret-prepared'),
                    error=ans.getheader('x-rusterpret-error'))
    finally:
        c.close()

@contextmanager
def serve(label,site,api=False):
    port=START+int(api)
    args=[str(BIN),'serve',str(site),'--port',str(port)]
    if api:
        args.append('--api')
    raw_log=FIX/f'server-{label}.log'
    with raw_log.open('wb') as log:
        proc=sp.Popen(args,cwd=REPO,env=dict(ENV,RUSTERPRET_TOKEN=secrets.token_urlsafe(24),
                                   DYLD_INSERT_LIBRARIES=str(ROOT/'bind.dylib'),
                                   MAC43_BIND_LOG=str(RAW/'external-binds.log')),stdout=log,
                      stderr=sp.STDOUT,start_new_session=True)
        try:
            expected=f'http://127.0.0.1:{port}'
            deadline=time.monotonic()+240
            while expected not in raw_log.read_text(errors='replace'):
                if proc.poll() is not None or time.monotonic()>deadline:
                    raise RuntimeError(f'{label}: server start failed')
                time.sleep(.15)
            p=exec_(['/usr/sbin/lsof','-nP','-a','-p',str(proc.pid),'-iTCP','-sTCP:LISTEN','-Fn'],ROOT)
            names=[line[1:] for line in p['stdout'].splitlines() if line.startswith('n')]
            emit('listeners', label=label, api=api, addresses=names, exit=p['exit'])
            assert p['exit']==0 and names==[f'127.0.0.1:{port}'],p
            yield port
        finally:
            if proc.poll() is None:
                proc.terminate()
            try:
                proc.wait(timeout=12)
            except sp.TimeoutExpired:
                os.killpg(proc.pid,signal.SIGKILL)
                proc.wait()
            log_text=scrub(raw_log.read_text(errors='replace'))
            log_text=re.sub(r'(https?://[^\s]+)[?]token=[^\s]+',r'\1?token=<redacted>',log_text)
            (RAW/f'server-{label}.log').write_text(log_text)

def unicode_names():
    source = r"""use std::fs;

fn path(case: &str) -> &str {
    match case {
        "dot" => ".résumé",
        "lower" => "übersicht.txt",
        "directory" => "Ärger/ordinary.txt",
        "japanese" => "日本.txt",
        "marked" => "\u{200f}marked.txt",
        "control" => "uebersicht.txt",
        _ => panic!("unknown case"),
    }
}

pub fn run(case: &str) -> String {
    format!("{:?}", fs::read_to_string(path(case)).map_err(|error| error.kind()))
}
"""
    main = r"""fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let case = &args[0];
    if args.get(1).is_some_and(|action| action == "create") {
        let path = std::path::Path::new(path(case));
        if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, format!("ordinary content: {case}\n")).unwrap();
    }
    print!("{}", run(case));
}
"""
    test = compile_("unicode-names", source, main)
    cases = {
        "dot": ".résumé", "lower": "übersicht.txt", "directory": "Ärger/ordinary.txt",
        "japanese": "日本.txt", "marked": "\u200fmarked.txt", "control": "uebersicht.txt",
    }
    for api in (False, True):
        label = "unicode-api" if api else "unicode-http"
        native, site = pair_dir(label, api)
        page(site, "unicode", source)
        with serve(label, site, api) as port:
            for case, name in cases.items():
                made = [exec_([test, case, "create"], folder) for folder in (native, site)]
                n = exec_([test, case], native)
                h = body(port, "unicode", case=case)
                expected_native = "Ok(" + json.dumps(f"ordinary content: {case}\n") + ")"
                native_ok = n["exit"] == 0 and n["stdout"] == expected_native
                prepared = all(file["exit"] == 0 and file["stdout"] == expected_native for file in made)
                hidden = api and case == "dot"
                expected_status = 501 if hidden else 200
                cause = "API-Punktdateiregel" if (
                    h["status"] == 501 and h["error"] == "unsupported"
                    and "which the interface for programs may not read" in h["body"]
                    and "do not start with a dot" in h["body"]
                ) else None
                equal = native_ok and prepared and h["status"] == expected_status and (
                    cause == "API-Punktdateiregel" if hidden else n["stdout"] == h["body"]
                )
                emit("unicode", label=label, case=case, name=name, fixture_creation=made,
                     native=n, http=h, expected_http_status=expected_status, cause=cause,
                     agrees_with_expected=equal,
                     verdict="gleich" if equal else "abweichend")

def reserved_names():
    source = """use std::fs;

pub fn run(name: &str) -> String {
    format!("{:?}", fs::write(name, "ordinary content"))
}
"""
    _, site = pair_dir('reserved-names')
    page(site, 'create', source)
    with serve('reserved-names', site) as port:
        assert sorted(path.name for path in site.iterdir()) == ['create.rs']
        for name, status in (('.rusterpret-copy-x',501),('.Rusterpret-Copy-x',501),('ordinary.txt',200)):
            path = site / name
            assert not path.exists() and not path.is_symlink()
            reply = body(port,'create',name=name)
            present = path.is_file()
            content = path.read_text() if present else None
            expected = (reply['error']=='unsupported' and 'its name begins with' in reply['body']
                        and not path.exists() and not path.is_symlink()
                        if status==501 else present and content=='ordinary content')
            assert not any(p.is_dir() for p in site.iterdir())
            emit('reserved-names',name=name,expected_status=status,before_absent=True,
                 http=reply,present=present,content=content,
                 verdict='gleich' if reply['status']==status and expected else 'abweichend')


if __name__ == "__main__":
    ports("vorher")
    try:
        reserved_names()
        unicode_names()
    finally:
        ports("nachher")
    for group, count in (("reserved-names", 3), ("unicode", 12)):
        rows = [json.loads(row) for row in (RAW / f"{group}.jsonl").read_text().splitlines()]
        assert len(rows) == count
        assert all(row["verdict"] == "gleich" for row in rows), group
