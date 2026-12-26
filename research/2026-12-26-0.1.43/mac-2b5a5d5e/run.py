from contextlib import contextmanager
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import secrets
import signal
import socket
import stat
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
assert (START, END) == (29220, 29239)
ENV = dict(os.environ, RUSTUP_TOOLCHAIN=RUST, CARGO_HOME=str(ROOT/'cargo'),
           CARGO_TARGET_DIR=str(ROOT/'target'), RUSTERPRET_CACHE=str(ROOT/'cache'),
           TZ='UTC', LC_ALL='C', RUSTERPRET_TEST_SKIP='fifo,isolation-probe,fs-race')
for key in ('RUSTERPRET_TARGET', 'RUSTERPRET_SYSROOT', 'RUSTFLAGS', 'RUSTC_WRAPPER'):
    ENV.pop(key, None)
os.umask(0o022)
ACCEPT = (REPO/'tests/acceptance.rs').read_text()
HIST = ROOT/'input2/evidence'
P1 = ROOT/'input1/source'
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
        proc=sp.Popen(args,cwd=REPO,env=dict(ENV,RUSTERPRET_TOKEN=secrets.token_urlsafe(24)),stdout=log,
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

def compare(group, record, native, http, match=None):
    if match is None:
        match=native['stdout']==http['body']
    equal=native['exit']==0 and http['status']==200 and match
    emit(group, **record, native=native, http=http, verdict='gleich' if equal else 'abweichend')
    return equal

def source_const(name):
    return ACCEPT.split(name,1)[1].split('r#"',1)[1].split('"#;',1)[0]

def main_pair(left, right, args):
    return ('fn main() { let mut given = std::env::args().skip(1); '
            + ''.join(f'let {a}=given.next().unwrap();' for a in (left,right) if a)
            + 'print!("{}",run('+args+')); }')

def reach():
    block=ACCEPT.split('fn a_page_reaches_files_only_inside_its_folder()',1)[1]
    _,site=pair_dir('accept-reach')
    for rel,key in [('reach','source'),('listing','listing'),('ways','ways')]:
        code=re.search(r'let '+key+r' = ("[^\n]*");',block)[1]
        page(site,rel,json.loads(code))
    page(site,'index','pub fn run() -> String {String::new()}')
    (site/'.daten').mkdir()
    (site/'inner').mkdir()
    (site/'.daten/inward').symlink_to('target.txt')
    def expect(case, route, wanted, **query):
        ans=body(port,route,**query)
        eq=ans['status']==200 and ans['body']==wanted
        emit('accept-reach',case=case,expected=wanted,http=ans,verdict='gleich' if eq else 'abweichend')
    def state(case, path, text=None, mode=None):
        p=site/path
        want=text if mode is None else oct(mode)
        actual=p.read_text() if mode is None else oct(stat.S_IMODE(p.stat().st_mode))
        emit('accept-reach',case=case,expected=want,actual=actual,
             verdict='gleich' if actual==want else 'abweichend')
    with serve('accept-reach',site) as port:
        def asked(path,wanted,text=None):
            query=dict(path=path)
            if text is not None:
                query['text']=text
            expect(path,'reach',wanted,**query)
        asked('.daten/missing/inner.txt','Err(NotFound)','innen')
        asked('.daten/inner.txt','Ok("")','innen')
        asked('.daten/inward','Ok("")','durch')
        state('write through internal link','.daten/target.txt','durch')
        asked('.daten/../.daten/inner.txt','Ok("innen")')
        asked(str(site/'.daten/absolute.txt'),'Ok("")','ganz')
        asked('.daten/absolute.txt','Ok("ganz")')
        expect('listing','listing',str(len(list(site.iterdir()))))
        (site/'inner/deeper').mkdir()
        (site/'inner/x.txt').write_text('innen')
        for way,path,other,expected in [
            ('here','','',f'Ok("{site}")'),('real','inner/./deeper/..','',f'Ok("{site}/inner")'),
            ('make','inward','inner','Ok("")'),('list','inward','','Ok("2")'),
            ('link','inward','','Ok("inner")'),('kind','inward','','Ok("true")'),
            ('kind','.daten/inward','','Ok("true")'),('hard','inner/x.txt','inner/y.txt','Ok("")'),
            ('copy','inner/x.txt','inner/z.txt','Ok("5")'),('mode','inner/z.txt','','Ok("")')]:
            query=dict(way=way,path=path)
            if other:
                query['other']=other
            expect(way,'ways',expected,**query)
        state('hard link content','inner/y.txt','innen')
        state('copied content','inner/z.txt','innen')
        state('changed permissions','inner/z.txt',mode=0o600)

def snapshot(folder,name):
    f=folder/name
    try:
        s=f.lstat()
    except FileNotFoundError:
        return {'exists':False}
    mode=s.st_mode
    data=dict(exists=True,mode=oct(mode),links=s.st_nlink)
    if stat.S_ISLNK(mode):
        data['link']=os.readlink(f)
    if stat.S_ISREG(mode):
        contents=f.read_bytes()
        listing=exec_(['/usr/bin/xattr',name], folder)
        details={key:exec_(['/usr/bin/xattr','-px',key,name],folder)
                 for key in listing['stdout'].splitlines()}
        acl=exec_(['/bin/ls','-lde',name],folder)
        try:
            fork={'bytes_hex':(f/'..namedfork/rsrc').read_bytes().hex()}
        except OSError as e:
            fork={'errno':e.errno,'message':e.strerror}
        data.update(size=len(contents),sha256=hashlib.sha256(contents).hexdigest(),
                    flags=s.st_flags,hidden=bool(s.st_flags&stat.UF_HIDDEN),
                    mtime_ns=s.st_mtime_ns,xattrs=details,xattr_listing=listing,
                    acl=re.findall(r'^\s*\d+:\s+(.+)$',acl['stdout'],re.M),acl_exit=acl['exit'],
                    acl_stderr=acl['stderr'],fork=fork)
        if len(contents)<=128:
            data['data_hex']=contents.hex()
    return data

def copy_state(folder):
    old=1_500_000_000_000_000_000
    states={}
    for f in sorted(folder.iterdir()):
        if f.suffix=='.rs':
            continue
        data=snapshot(folder,f.name)
        if 'mtime_ns' in data:
            data['mtime_is_old']=data.pop('mtime_ns')==old
        states[f.name]=data
    return states

def prepare_command(section, mode, folder, feature,args):
    p=exec_(args, folder)
    emit('b11-preparation',section=section,mode=mode,feature=feature,command=str(args),**p)
    return p['exit']==0

def copy_acceptance():
    contents=ACCEPT.split('impl Copies {',1)[1]
    source=source_const('impl Copies {')
    tests=re.findall(r'"([^"]+)"',contents.split("const CASES:",1)[1].split('];',1)[0])
    assert len(tests)==17
    setup=contents[contents.index('    const OLD:'):contents.index('    fn dressed')]
    setup=setup.replace('        if cfg!(target_os = "macos") {\n            Self::dressed(place);\n        }\n','')
    assert 'dressed(' not in setup
    helper='''use std::{fs, path::Path, process::Command, time::{Duration,SystemTime}};
use std::os::unix::fs::PermissionsExt;
struct Copies;
impl Copies {
'''+setup+'''
}
fn main() {
    if std::env::args().nth(1).as_deref()==Some("fork") {
        fs::write("carried.txt/..namedfork/rsrc",b"a resource fork").expect("a resource fork");
    } else {
        Copies::laid(Path::new("."));
    }
}
'''
    prep=compile_('copies-setup',helper,'')
    test=compile_('copies',source,main_pair('case','','&case'))
    targets = dict(new='made-new.txt',kept='made-modes.txt',tool='made-tool.sh',
                   over='there.txt',shut='shut.txt',**{'from-link':'made-from-link.txt',
                   'to-link':'there.txt','to-loose':'nothing.txt'},folder='made-folder',into='folder',
                   same='same.txt',missing='made-absent.txt',nowhere='absent/made.txt',empty='made-empty.txt',
                   large='made-large.bin',carried='made-carried.txt',marked='marked.txt')
    for api in (False,True):
        label='copies-api' if api else 'copies-http'
        native,site=pair_dir(label,api)
        page(site,'copies',source)
        prep_ok=True
        for mode, folder in [('native',native),(site.name,site)]:
            prepared=prepare_command(label,mode,folder,'base', [prep])
            prep_ok &= prepared
            if not prepared:
                continue
            for key,cmd in [
                ('source xattr',['xattr','-w','com.example.kept','of the source','carried.txt']),
                ('target xattr',['xattr','-w','com.example.own','of the target','marked.txt']),
                ('hidden',['chflags','hidden','carried.txt']),
                ('ACL',['chmod','+a','everyone deny delete','carried.txt']),
                ('resource fork',[prep,'fork'])]:
                prepare_command(label,mode,folder,key,cmd)
            emit('b11-preparation-state',section=label,mode=mode,source=snapshot(folder,'carried.txt'),
                 marked=snapshot(folder,'marked.txt'))
        if not prep_ok:
            for case in tests:
                emit('b11-copy-cases',section=label,case=case,verdict='nicht ausführbar')
            continue
        with serve(label,site,api) as port:
            for case in tests:
                n=exec_([test,case],native)
                h=body(port,'copies',case=case)
                ns,hs=copy_state(native),copy_state(site)
                target=targets[case]
                different=sorted(name for name in ns.keys()|hs.keys() if ns.get(name)!=hs.get(name))
                emit('b11-copy-states',section=label,case=case,target=target,
                     native=ns.get(target),http=hs.get(target),differences=different)
                compare('b11-copy-cases',dict(section=label,case=case,
                        direct_state_equal=ns.get(target)==hs.get(target)),n,h,
                        n['stdout']==h['body'] and ns.get(target)==hs.get(target))
            emit('b11-copy-tree',section=label,native=ns,http=hs,
                 differences=sorted(name for name in ns.keys()|hs.keys() if ns.get(name)!=hs.get(name)))

def original():
    source=(P1/'fs.rs').read_text()
    native,site=pair_dir('archive1')
    page(site,'narrow',source)
    test=compile_('narrow',source,main_pair('op','case','&op,&case'))
    copy_cases=('mode640','mode755','mtime','sourceattr','targetattr')
    setup={}
    old=978307200123456789
    for folder in (native,site):
        for case in copy_cases:
            p=folder/'data'/case
            p.mkdir(parents=True)
            src,dst=p/'src',p/'dst'
            src.write_bytes(b'copy-v1\n')
            src.chmod(0o755 if case=='mode755' else 0o640)
            os.utime(src,ns=(old,old))
            ready=True
            if case=='sourceattr':
                ready=prepare_command('archive1',folder.name,p,case,
                                      ['xattr','-w','org.rusterpret.source','source-value','src'])
            if case=='targetattr':
                dst.write_bytes(b'old\n')
                dst.chmod(0o600)
                os.utime(dst,ns=(old+10**9,old+10**9))
                ready=prepare_command('archive1',folder.name,p,case,
                                      ['xattr','-w','org.rusterpret.target','target-value','dst'])
            setup[folder,case]=ready
    with serve('archive1',site) as port:
        for case in copy_cases:
            npath,hpath=(p/'data'/case for p in (native,site))
            def pair(path):
                return {name:snapshot(path,name) for name in ('src','dst')}
            before=[pair(p) for p in (npath,hpath)]
            if not all(setup[f,case] for f in (native,site)):
                emit('b11-archive1',case=case,before=before,verdict='nicht ausführbar')
                continue
            n=exec_([test,'copy',case],native)
            h=body(port,'narrow',op='copy',case=case)
            after=[pair(p) for p in (npath,hpath)]
            compare('b11-archive1',dict(case=case,before=before,after=after),n,h,
                    after[0]==after[1] and n['stdout']==h['body'])

def extended():
    source=(HIST/'extra-page.rs').read_text()
    test=compile_('extra',source,main_pair('op','id','&op,&id'))
    for api in (False,):
        label='extra-api' if api else 'extra-http'
        native,site=pair_dir(label,api)
        page(site,'compare',source)
        with serve(label,site,api) as port:
            for feature,cmd in [
                ('hidden',['chflags','hidden','source.bin']),
                ('acl',['chmod','+a','everyone allow read','source.bin']),
                ('resource',['xattr','-wx','com.apple.ResourceFork','525352432d50524f424500ff','source.bin'])]:
                ident=f'copy-{feature}'
                setups=[]
                paths=[]
                for folder in (native,site):
                    p=folder/ident
                    p.mkdir()
                    (p/'source.bin').write_bytes(b'copy data\x00\xff\n')
                    ready=prepare_command(label,folder.name,p,feature,cmd)
                    source_state=snapshot(p,'source.bin')
                    present={'hidden':source_state['hidden'],'acl':bool(source_state['acl']),
                             'resource':'com.apple.ResourceFork' in source_state['xattrs']}[feature]
                    setups.append(ready and present)
                    paths.append(p)
                def state(p):
                    return {name:snapshot(p,name) for name in ('source.bin','copy.bin')}
                before=[state(p) for p in paths]
                if not all(setups):
                    emit('b11-archive2',case=feature,before=before,verdict='nicht ausführbar')
                    continue
                n=exec_([test,'copy',ident],native)
                h=body(port,'compare',op='copy',id=ident)
                after=[state(p) for p in paths]
                def stable(states):
                    return [{key:v for key,v in s.items() if key!='mtime_ns'} for s in states.values()]
                equal=stable(after[0])==stable(after[1]) and n['stdout']==h['body']
                compare('b11-archive2',dict(case=feature,before=before,after=after),n,h,equal)

def remnants():
    for parent in sorted(FIX.iterdir()):
        if not parent.is_dir() or parent==SRC:
            continue
        for folder in sorted(parent.iterdir()):
            if not folder.is_dir():
                continue
            errors=[]
            found=[]
            for base,dirs,files in os.walk(folder,followlinks=False,onerror=lambda e:errors.append(str(e))):
                found.extend(str((Path(base)/n).relative_to(folder))
                             for n in dirs+files if n.startswith('.rusterpret-copy-'))
            emit('copy-remnants',folder=str(folder.relative_to(FIX)),found=sorted(found),errors=errors)


def unicode_names():
    source = r"""use std::fs;

fn path(case: &str) -> &str {
    match case {
        "dot" => ".résumé",
        "lower" => "übersicht.txt",
        "directory" => "Ärger/ordinary.txt",
        "japanese" => "日本.txt",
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
        "japanese": "日本.txt", "control": "uebersicht.txt",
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
                ordinary = case == "control"
                native_ok = n["exit"] == 0 and n["stdout"] == expected_native
                prepared = all(file["exit"] == 0 and file["stdout"] == expected_native for file in made)
                equal = native_ok and prepared and h["status"] == 200 and n["stdout"] == h["body"]
                refusal = h["status"] == 501 and h["error"] == "unsupported" and "which is or could be the folder Rusterpret copies a file through on macOS" in h["body"]
                emit("unicode", label=label, case=case, name=name, fixture_creation=made,
                     native=n, http=h, expected_http_status=200 if ordinary else 501,
                     agrees_with_expected=native_ok and prepared and (equal if ordinary else refusal),
                     verdict="gleich" if equal else "abweichend" if prepared and native_ok else "nicht ausführbar")

if __name__=='__main__':
    ports('vorher')
    errored=[]
    try:
        for task in (reach,copy_acceptance,original,extended,unicode_names):
            print(task.__name__,flush=True)
            try:
                task()
            except Exception:
                import traceback
                msg=traceback.format_exc()
                emit('harness-errors',task=task.__name__,traceback=msg)
                errored.append(task.__name__)
                print(scrub(msg),flush=True)
    finally:
        remnants()
        ports('nachher')
    if errored:
        raise SystemExit('Fehler in '+', '.join(errored))
