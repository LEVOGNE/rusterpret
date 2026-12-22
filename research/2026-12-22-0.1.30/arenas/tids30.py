import os, subprocess, sys, threading, time, urllib.request
from pathlib import Path
work=Path(sys.argv[1]); port=int(sys.argv[2]); program=sys.argv[3]
site=work/"site"; site.mkdir(parents=True, exist_ok=True)
page=Path(os.environ["TMPDIR"])/"wt/tests/programs/abstractions.rs"
(site/"p0.rs").write_text(page.read_text())
env={k:v for k,v in os.environ.items() if not k.startswith(("RUSTERPRET_","CARGO_","RUSTC"))}
env["RUSTERPRET_CACHE"]=str(work/"cache")
log=work/"server.txt"
s=subprocess.Popen([program,"serve",".","--port",str(port)],cwd=site,stdout=open(log,"w"),stderr=subprocess.STDOUT,env=env)
while "\nhttp://" not in log.read_text(): time.sleep(0.05)
urllib.request.urlopen(f"http://127.0.0.1:{port}/p0?x=7").read()
kids=[]
for t in os.listdir(f"/proc/{s.pid}/task"):
    try: kids+=open(f"/proc/{s.pid}/task/{t}/children").read().split()
    except OSError: pass
w=kids[0]
events=[]; stop=[False]
def watch():
    prev=set()
    while not stop[0]:
        try: now={(t,open(f"/proc/{w}/task/{t}/comm").read().strip()) for t in os.listdir(f"/proc/{w}/task")}
        except OSError: continue
        for x in now-prev: events.append((time.perf_counter(),"+",x))
        for x in prev-now: events.append((time.perf_counter(),"-",x))
        prev=now
th=threading.Thread(target=watch); th.start()
for n in range(3):
    t0=time.perf_counter(); (site/"p0.rs").write_text(page.read_text()+f"\n// {n}\n")
    events.append((t0,"save",n))
    urllib.request.urlopen(f"http://127.0.0.1:{port}/p0?x=7").read()
    events.append((time.perf_counter(),"answered",n))
    time.sleep(0.3)
stop[0]=True; th.join(); s.terminate(); s.wait()
base=events[0][0]
for e in sorted(events): print(f"{(e[0]-base)*1000:9.2f}", e[1], e[2])
