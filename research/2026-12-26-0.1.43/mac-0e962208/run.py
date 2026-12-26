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
assert (START, END) == (28220, 28239)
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

def chains():
    source=source_const('fn a_path_over_many_links_')
    native,site=pair_dir('accept-links')
    page(site,'links',source)
    test=compile_('links',source,main_pair('way','count','&way,&count'))
    sizes=(16,17,31,32,33,34,40,41,42)
    for folder in (native,site):
        (folder/'real').mkdir()
        (folder/'target.txt').write_text('x')
        (folder/'real/inner.txt').write_text('in')
        (folder/'real/back').symlink_to('..')
        for n in sizes:
            chain=folder/f'chains/{n}'
            chain.mkdir(parents=True)
            for name,end in [('link','../../target.txt'),('dir','../../real')]:
                for i in range(1,n+1):
                    (chain/f'{name}-{i}').symlink_to(f'{name}-{i-1}' if i>1 else end)
    with serve('accept-links',site) as port:
        for way in ('read','data','real','open','list','through','twice','first','body','long'):
            for n in (1022,1023,1024,4094,4095,4096) if way=='long' else sizes:
                compare('accept-links',dict(way=way,count=n),exec_([test,way,str(n)],native),
                        body(port,'links',way=way,count=n))

def files():
    source=(REPO/'tests/programs/files.rs').read_text()
    native,site=pair_dir('accept-files')
    page(site,'files',source)
    test=compile_('files',source,main_pair('x','','x.parse().unwrap()'))
    for folder in (native,site):
        (folder/'.f27/l/sub').mkdir(parents=True)
        (folder/'.f27/l/sub/up').symlink_to('../target.txt')
    with serve('accept-files',site) as port:
        for round_number in range(2):
            for x in range(35):
                compare('accept-files',dict(round=round_number+1,x=x),
                        exec_([test,str(x)],native),body(port,'files',x=x))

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
    read_cases=('31','32','33','40','loop')
    setup={}
    old=978307200123456789
    for folder in (native,site):
        for case in read_cases:
            p=folder/'data'/case
            p.mkdir(parents=True)
            if case=='loop':
                (p/'a').symlink_to('b')
                (p/'b').symlink_to('a')
            else:
                (p/'target').write_bytes(b'x')
                names=['a']+[f'link{i:02}' for i in range(1,int(case))]
                for name,target in zip(names,names[1:]+['target']):
                    (p/name).symlink_to(target)
            emit('b15-fixtures',section='archive1',mode=folder.name,case=case,
                 links={f.name:os.readlink(f) for f in sorted(p.iterdir()) if f.is_symlink()})
        for case in copy_cases:
            p=folder/'data'/case
            p.mkdir()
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
        for case in read_cases:
            for op in ('read','metadata','canonicalize'):
                n=exec_([test,op,case],native)
                h=body(port,'narrow',op=op,case=case)
                lhs=n['stdout'].replace(str(native),'<root>')
                rhs=h['body'].replace(str(site),'<root>')
                if op=='metadata' and lhs.startswith('Ok(') and rhs.startswith('Ok('):
                    lhs,rhs=(v.split('; metadata=')[0] for v in (lhs,rhs))
                compare('b15-archive1',dict(case=case,op=op),n,h,lhs==rhs)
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

def realpath_history():
    source=(HIST/'b15-page.rs').read_text()
    native,site=pair_dir('archive2-realpath')
    page(site,'lookup',source)
    test=compile_('lookup',source,main_pair('n','','n.parse().unwrap()'))
    for folder in (native,site):
        for n in range(33,41):
            p=folder/f'chain-{n}'
            p.mkdir()
            (p/'target.txt').write_text('private fixture\n')
            for i in range(n):
                (p/f'link-{i:02}').symlink_to(f'link-{i+1:02}' if i+1<n else 'target.txt')
            emit('b15-fixtures',section='archive2-realpath',mode=folder.name,case=n,
                 links={f.name:os.readlink(f) for f in sorted(p.iterdir()) if f.is_symlink()})
    with serve('archive2-realpath',site) as port:
        for n in range(33,41):
            native_result=exec_([test,str(n)],native)
            h=body(port,'lookup',n=n)
            compare('b15-realpath',dict(links=n),native_result,h,
                    native_result['stdout'].replace(str(native),'<root>')==h['body'].replace(str(site),'<root>'))

def intermediate(folder,first,count,leaf):
    names=[first]+[f'{first}-{i:02}' for i in range(1,count)]+[leaf]
    for name,dest in zip(names,names[1:]):
        (folder/name).symlink_to(dest)
    return dict(zip(names,names[1:]))

def extended():
    source=(HIST/'extra-page.rs').read_text()
    source=source.replace('        "open_write" =>', '''        "open_create" => told(OpenOptions::new().write(true).create(true).open(&file)
            .and_then(|mut handle| handle.write_all(b"create changed\\n"))),
        "open_write" =>''')
    assert '"open_create"' in source
    test=compile_('extra',source,main_pair('op','id','&op,&id'))
    for api in (False,True):
        label='extra-api' if api else 'extra-http'
        native,site=pair_dir(label,api)
        page(site,'compare',source)
        cases=['double'] if api else ['32','33','40','double']
        ops=('read','metadata','read_dir','symlink_metadata','read_link','open_write','fs_write')
        trials=[(case,op) for case in cases for op in ops]+[('33','open_create')]
        with serve(label,site,api) as port:
            for case,op in trials:
                ident=f'{case}-{op}'
                files=[]
                for folder in (native,site):
                    p=folder/ident
                    target=p/'target'
                    target.mkdir(parents=True)
                    outer=intermediate(p,'kette',16 if case=='double' else int(case),'target')
                    inner={}
                    if case=='double':
                        inner=intermediate(target,'innen',17,'leaf')
                        target=target/'leaf'
                        target.mkdir()
                    file=target/'datei.txt'
                    file.write_bytes(b'fixture\n')
                    files.append(file)
                    emit('b15-fixtures',section=label,mode=folder.name,case=ident,
                         outer=outer,inner=inner)
                before=[f.read_bytes().hex() for f in files]
                n=exec_([test,op,ident],native)
                h=body(port,'compare',op=op,id=ident)
                after=[f.read_bytes().hex() for f in files]
                compare('b15-extra',dict(section=label,chain='16+17' if case=='double' else case,
                        op=op,before=before,after=after),n,h,
                        n['stdout']==h['body'] and after[0]==after[1])
            if api:
                continue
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

if __name__=='__main__':
    ports('vorher')
    errored=[]
    try:
        for task in (chains,files,reach,copy_acceptance,original,realpath_history,extended):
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
