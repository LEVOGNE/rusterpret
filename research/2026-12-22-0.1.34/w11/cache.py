import os,subprocess,time,urllib.request,urllib.error,sys
T=os.environ['TMPDIR']; W=T+'/w11b'; log=W+'/log.txt'
env={os.fsencode(k):os.fsencode(v) for k,v in os.environ.items()}
env[b'RUSTERPRET_CACHE']=os.fsencode(W)+b'/cache\xff'; env[b'RUSTERPRET_TOKEN']=b't'*32
p=subprocess.Popen([sys.argv[1],'serve',W+'/p','--port','29736','--analysis-limit','40']+sys.argv[2:],stdout=open(log,'w'),stderr=subprocess.STDOUT,env=env)
try:
    for _ in range(1200):
        if 'http://' in open(log,errors='replace').read() or p.poll() is not None: break
        time.sleep(0.1)
    print('exit',p.poll())
    if p.poll() is None:
        t=time.time()
        try: r=urllib.request.urlopen('http://127.0.0.1:29736/',timeout=120); print(r.status,r.read().decode()[:300])
        except urllib.error.HTTPError as e: print(e.code,e.read().decode(errors='replace')[:400])
        except Exception as e: print('ERR',e)
        print('took',round(time.time()-t,1))
    print(open(log,errors='replace').read()[:500].replace(T,'<T>'))
finally:
    p.terminate(); p.wait()
