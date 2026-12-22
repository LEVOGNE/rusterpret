import os,subprocess,time,urllib.request,urllib.error,sys,threading
T=os.environ['TMPDIR']; W=T+'/w11b'; log=W+'/log10.txt'
env={os.fsencode(k):os.fsencode(v) for k,v in os.environ.items()}
env[b'RUSTERPRET_CACHE']=os.fsencode(W)+b'/cache\xff'; env[b'RUSTERPRET_TOKEN']=b't'*32
p=subprocess.Popen([sys.argv[1],'serve',W+'/p','--port','29736']+sys.argv[2:],stdout=open(log,'w'),stderr=subprocess.STDOUT,env=env)
seen=set(); stop=False
def watch():
    while not stop:
        for d in os.listdir('/proc'):
            if d.isdigit():
                try:
                    st=open(f'/proc/{d}/stat').read().rsplit(')',1)[1].split()
                    if int(st[1])==p.pid: seen.add((int(d),open(f'/proc/{d}/cmdline','rb').read().split(b'\0')[1][:12]))
                except Exception: pass
        time.sleep(0.002)
t=threading.Thread(target=watch); t.start()
try:
    for _ in range(1200):
        if 'http://' in open(log,errors='replace').read() or p.poll() is not None: break
        time.sleep(0.1)
    times=[];codes=[]
    for i in range(10):
        a=time.time()
        try: r=urllib.request.urlopen('http://127.0.0.1:29736/',timeout=120); codes.append(r.status)
        except urllib.error.HTTPError as e: codes.append(e.code); e.read()
        times.append(round((time.time()-a)*1000,1))
    time.sleep(0.5)
    out=open(log,errors='replace').read()
    print('codes',codes); print('ms',times)
    print('children seen',len(seen), sorted({c for _,c in seen}))
    print('lines "is not valid UTF-8":',out.count('is not valid UTF-8'),'| "preparing the standard library":',out.count('preparing the standard library'),'| cargo "invalid UTF-8":',out.count('invalid UTF-8 was detected'))
    print('server alive',p.poll() is None)
finally:
    stop=True; t.join(); p.terminate(); p.wait()
