import os,subprocess,sys,time,statistics,urllib.request
W=os.environ['TMPDIR']+'/hb'
progs=[p.split('=',1) for p in sys.argv[1:]]
print("round\tprogram\tx\tmedian ms\tp95 ms\tsteps")
for r in range(3):
    for tag,prog,cache in ((t,p.split(',')[0],p.split(',')[1]) for t,p in (progs if r%2==0 else progs[::-1])):
        env=dict(os.environ,RUSTERPRET_CACHE=cache); log=W+f'/t-{tag}.txt'
        s=subprocess.Popen([prog,'serve','.','--port','29737'],cwd=W+'/site',stdout=open(log,'w'),stderr=subprocess.STDOUT,env=env)
        while 'http://' not in open(log).read(): time.sleep(0.05)
        for x in (40,1000,20000):
            ts=[]
            for i in range(200 if x<20000 else 40):
                b=time.perf_counter(); urllib.request.urlopen(f'http://127.0.0.1:29737/?x={x}').read(); ts.append((time.perf_counter()-b)*1000)
            ts.sort()
            print(f"{r+1}\t{tag}\t{x}\t{statistics.median(ts):.3f}\t{ts[int(len(ts)*.95)-1]:.3f}",flush=True)
        s.terminate(); s.wait()
