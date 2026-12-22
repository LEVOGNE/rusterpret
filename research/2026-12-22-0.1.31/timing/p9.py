import os,subprocess,time,json,urllib.request,urllib.error,sys,statistics,random
T=os.environ['TMPDIR']; W=T+'/p9'; binary=sys.argv[1]; port=29734
cache=os.path.realpath(W+'/cache'); os.makedirs(cache,exist_ok=True)
home=os.path.realpath(os.environ.get('CARGO_HOME',os.path.expanduser('~/.cargo')))
tool=subprocess.run(['rustc','--print','sysroot'],capture_output=True,text=True,cwd=T+'/wt31').stdout.strip()
log=W+'/log.txt'
p=subprocess.Popen([binary,'serve',W+'/site','--port',str(port),'--api'],stdout=open(log,'w'),stderr=subprocess.STDOUT,env=dict(os.environ,RUSTERPRET_CACHE=cache,RUSTERPRET_TOKEN='t'))
def api(op,args):
    r=urllib.request.Request(f'http://127.0.0.1:{port}/.rusterpret/api/{op}',data=json.dumps(args).encode(),headers={'Authorization':'Bearer t','Content-Type':'application/json'})
    t=time.perf_counter()
    try: b=urllib.request.urlopen(r).read()
    except urllib.error.HTTPError as e: b=e.read()
    return (time.perf_counter()-t)*1000,b
try:
    for _ in range(600):
        if 'http://' in open(log).read(): break
        time.sleep(0.1)
    forms={'text':lambda g,i:f'compile_error!("G[{g}/] {i}");\n\npub fn run() -> u8 {{\n    1\n}}\n',
           'file':lambda g,i:f'#[path = "{g}/guessed.rs"]\nmod guessed;\n\npub fn run() -> u8 {{\n    {i%200}\n}}\n'}
    out=[]
    for name,right in (('cache',cache),('cargo-home',home),('toolchain',tool)):
        wrong=''.join('/' if c=='/' else 'g' for c in right)
        for form,make in forms.items():
            api('evaluate',{'source':make(right,0)}); api('evaluate',{'source':make(wrong,0)})
            xs={'right':[], 'wrong':[]}
            for i in range(1,1001):
                order=[('right',right),('wrong',wrong)]
                if i%2: order.reverse()
                for k,g in order:
                    t,b=api('evaluate',{'source':make(g,i)})
                    assert b'"status":500' in b or b'"status":501' in b, b[:200]
                    xs[k].append(t)
            r=sorted(xs['right']); w=sorted(xs['wrong'])
            line=f"{name}\t{form}\tright median {r[500]:.3f} p95 {r[950]:.3f}\twrong median {w[500]:.3f} p95 {w[950]:.3f}\tdifference of medians {r[500]-w[500]:+.3f} ms"
            print(line,flush=True); out.append(line)
    open(W+'/result.txt','w').write('\n'.join(out)+'\n')
finally:
    p.terminate(); p.wait()
