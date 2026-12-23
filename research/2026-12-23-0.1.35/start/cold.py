import os,subprocess,time,shutil,sys
T=os.environ['TMPDIR']
arms={'0.1.34':T+'/pub034/inst-line/bin/rusterpret','0.1.35':T+'/r035/cargo/from-crate/bin/rusterpret'}
for r in range(2):
    for name,b in (arms.items() if r%2==0 else list(arms.items())[::-1]):
        c=T+'/st/coldcache'; shutil.rmtree(c,ignore_errors=True)
        t=time.time(); p=subprocess.Popen([b,'serve',T+'/st/p','--port','29736'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=dict(os.environ,RUSTERPRET_CACHE=c))
        for line in p.stdout:
            if line.startswith('http://'): break
        print(name, round(time.time()-t,1),'s', open('/proc/loadavg').read().split()[0], flush=True); p.terminate(); p.wait()
shutil.rmtree(T+'/st/coldcache',ignore_errors=True)
