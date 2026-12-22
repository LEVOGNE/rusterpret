import os,subprocess,time,socket,json,shutil,re
T=os.environ['TMPDIR']; W=T+'/cost33'
arms={'0.1.32 as installed':T+'/pub032/inst-line/bin/rusterpret','0.1.32-built here':T+'/ab9a0/target/release/rusterpret','0.1.33':T+'/measure-wt29/target/release/rusterpret'}
src=T+'/wt31/research/2026-12-04-first-crate/project'
generic='use std::collections::BTreeMap;\n\npub struct Kept<T>(pub T);\n\nimpl<T: std::fmt::Debug> Kept<T> {\n    pub fn shown(&self) -> String {\n        format!("{:?}", self.0)\n    }\n}\n\npub fn run() -> String {\n    let mut map: BTreeMap<String, Vec<Kept<u32>>> = BTreeMap::new();\n    map.entry(String::from("a")).or_default().push(Kept(REPLACED));\n    let shown: Vec<String> = map.values().flatten().map(Kept::shown).collect();\n    format!("{} {}", shown.join(","), strsim::hamming("abc", "abd").unwrap_or(9))\n}\n'
def get(port):
    s=socket.create_connection(('127.0.0.1',port)); s.sendall(f'GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n'.encode())
    b=b''
    while True:
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); return b
def run(name,spot=0):
    tag='abc'[list(arms).index(name)]; site=f'{W}/s4-{spot}'; cache=f'{W}/c4-{tag}'
    if not os.path.isdir(site):
        shutil.copytree(src,site)
    open(site+'/index.rs','w').write(generic.replace('REPLACED','0'))
    firsts=[]; logs=''
    for i in range(10):
        p=subprocess.Popen([arms[name],'serve',site,'--port','29733'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=cache))
        while True:
            l=p.stdout.readline()
            if l.startswith(b'http://') or not l: break
        t=time.perf_counter(); b=get(29733); firsts.append((time.perf_counter()-t)*1000)
        assert b' 200 ' in b.split(b'\r\n')[0]+b' ',b[-300:]
        if i<9: p.terminate(); logs=p.stdout.read().decode(); p.wait()
    edits=[]
    for r in range(1,201):
        open(site+'/index.rs','w').write(generic.replace('REPLACED',str(r)))
        t=time.perf_counter(); b=get(29733); edits.append((time.perf_counter()-t)*1000)
        assert b.endswith(f'{r} 1'.encode()),b[-80:]
    p.terminate(); p.wait()
    m=re.findall(r'prepared index.rs version 1 in \d+ ms \(([^)]*)\)',logs)
    return sorted(firsts)[5],sorted(edits)[100],sorted(edits)[190],(m[-1] if m else '')
names=list(arms); res={n:[] for n in names}
for n in names: run(n)
for r in range(6):
    for k,n in enumerate(names[r%3:]+names[:r%3]):
        res[n].append(run(n,(k+r//3)%3)); print(r,n,[x if isinstance(x,str) else round(x,3) for x in res[n][-1]],flush=True)
json.dump(res,open(W+'/result4.json','w'),indent=1)
for n in names:
    print(n,'| first request',round(min(x[0] for x in res[n]),3),'to',round(max(x[0] for x in res[n]),3),'| edit median',round(min(x[1] for x in res[n]),3),'to',round(max(x[1] for x in res[n]),3))
