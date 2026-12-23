import os,subprocess,time,socket,sys,json,statistics
T=os.environ['TMPDIR']; cache=sys.argv[1]; arms={'0.1.34':sys.argv[2],'0.1.35':sys.argv[3]}
res={k:{'port':[],'address':[]} for k in arms}
for r in range(60):
    for name in (list(arms) if r%2==0 else list(arms)[::-1]):
        t=time.perf_counter()
        p=subprocess.Popen([arms[name],'serve',T+'/st/p','--port','29736'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=dict(os.environ,RUSTERPRET_CACHE=cache))
        port=None
        while port is None:
            try: socket.create_connection(('127.0.0.1',29736)).close(); port=(time.perf_counter()-t)*1000
            except OSError: time.sleep(0.0005)
        for line in p.stdout:
            if line.startswith('http://'): break
        address=(time.perf_counter()-t)*1000
        res[name]['port'].append(port); res[name]['address'].append(address)
        p.terminate(); p.wait(); time.sleep(0.2)
json.dump(res,open(T+'/st/ab-'+os.path.basename(cache)+'.json','w'))
for k,v in res.items():
    for m,xs in v.items():
        xs=sorted(xs); print(k,m,'median',round(statistics.median(xs),2),'p95',round(xs[round(0.95*(len(xs)-1))],2),'min',round(xs[0],2),'max',round(xs[-1],2))
print(open('/proc/loadavg').read())
