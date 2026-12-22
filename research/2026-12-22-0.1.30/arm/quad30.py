import os, statistics, subprocess, sys, threading, time, urllib.request
from pathlib import Path
work=Path(sys.argv[1]); port=int(sys.argv[2]); tag=sys.argv[3]; program=sys.argv[4]; total=int(sys.argv[5]); pages=int(sys.argv[6])
site=work/"site"; site.mkdir(parents=True, exist_ok=True)
page=Path(os.environ["TMPDIR"])/"wt/tests/programs/abstractions.rs"
text=page.read_text()
for i in range(pages): (site/f"p{i}.rs").write_text(text)
env={k:v for k,v in os.environ.items() if not k.startswith(("RUSTERPRET_","CARGO_","RUSTC"))}
env["RUSTERPRET_CACHE"]=os.environ["TMPDIR"]+"/pub029/cache"
log=work/"server.txt"
s=subprocess.Popen([program,"serve",".","--port",str(port)],cwd=site,stdout=open(log,"w"),stderr=subprocess.STDOUT,env=env)
def workers():
    kids=[]
    for t in os.listdir(f"/proc/{s.pid}/task"):
        try: kids+=open(f"/proc/{s.pid}/task/{t}/children").read().split()
        except OSError: pass
    return kids
def arenas(k):
    n=0
    for line in open(f"/proc/{k}/maps").read().splitlines():
        f=line.split(); a,b=(int(x,16) for x in f[0].split("-"))
        if a%(64<<20)==0 and b-a<=(64<<20) and f[1]=="rw-p" and len(f)<6: n+=1
    return n
def anon(k):
    for line in open(f"/proc/{k}/status"):
        if line.startswith("RssAnon:"): return int(line.split()[1])/1024
try:
    while "\nhttp://" not in log.read_text(): time.sleep(0.05)
    lock=threading.Lock(); done=[0]; times=[]
    def client(i):
        name=f"p{i % pages}"
        while True:
            with lock:
                if done[0]>=total: return
                done[0]+=1; n=done[0]
            with lock:
                (site/f"{name}.rs").write_text(text+f"\n// {n}\n")
            began=time.perf_counter()
            urllib.request.urlopen(f"http://127.0.0.1:{port}/{name}?x=7",timeout=120).read()
            with lock: times.append((time.perf_counter()-began)*1000)
    ths=[threading.Thread(target=client,args=(i,)) for i in range(4)]
    for t in ths: t.start()
    for t in ths: t.join()
    ks=workers()
    a=[arenas(k) for k in ks]; m=[anon(k) for k in ks]
    times.sort(); n=len(times)
    load=open("/proc/loadavg").read().split()[0]
    print(f"{tag}\tpages {pages}\t{n}\tmedian {statistics.median(times):.3f}\tp95 {times[int(n*.95)-1]:.3f}\tp99 {times[int(n*.99)-1]:.3f}\tarenas {a}\tanon {' / '.join(f'{x:.1f}' for x in m)} sum {sum(m):.1f}\tload {load}", flush=True)
finally:
    s.terminate(); s.wait()
    waits=[l for l in log.read_text().splitlines() if l.startswith("lab:")]
    if waits:
        import re
        us=[int(re.search(r", (\d+) us",l).group(1)) for l in waits if " us" in l]
        lim=sum(1 for l in waits if "limit" in l)
        print(f"{tag}\twaits {len(us)} of {total}, limit reached {lim}, median {statistics.median(us) if us else 0} us, highest {max(us) if us else 0} us", flush=True)
