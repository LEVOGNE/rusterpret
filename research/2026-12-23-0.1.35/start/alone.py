import os,subprocess,time,sys,statistics,json
T=os.environ['TMPDIR']
arms={'0.1.34':(T+'/pub034/inst-line/bin/rusterpret',T+'/st/cache4'),'0.1.35':(T+'/wt35/target/release/rusterpret',T+'/st/cache3')}
res={k:[] for k in arms}
for r in range(60):
    for name in (list(arms) if r%2==0 else list(arms)[::-1]):
        b,c=arms[name]; t=time.perf_counter()
        p=subprocess.Popen([b,'serve',T+'/st/p','--port','29736'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=dict(os.environ,RUSTERPRET_CACHE=c))
        for line in p.stdout:
            if line.startswith('http://'): break
        res[name].append((time.perf_counter()-t)*1000); p.terminate(); p.wait(); time.sleep(0.2)
json.dump(res,open(T+'/st/ab2-alone.json','w'))
for k,xs in res.items():
    xs=sorted(xs); print(k,'alone, address median',round(statistics.median(xs),2),'p95',round(xs[round(0.95*(len(xs)-1))],2),'min',round(xs[0],2),'max',round(xs[-1],2))
print(open('/proc/loadavg').read())
