import os, subprocess, sys, threading, time, urllib.request, collections
from pathlib import Path
work=Path(sys.argv[1]); port=int(sys.argv[2]); program=sys.argv[3]
site=work/"site"; site.mkdir(parents=True, exist_ok=True)
page=Path(os.environ["TMPDIR"])/"wt/tests/programs/abstractions.rs"
for i in range(4): (site/f"p{i}.rs").write_text(page.read_text())
env={k:v for k,v in os.environ.items() if not k.startswith(("RUSTERPRET_","CARGO_","RUSTC"))}
env["RUSTERPRET_CACHE"]=str(work/"cache")
log=work/"server.txt"
s=subprocess.Popen([program,"serve",".","--port",str(port)],cwd=site,stdout=open(log,"w"),stderr=subprocess.STDOUT,env=env)
while "\nhttp://" not in log.read_text(): time.sleep(0.05)
done=[0]; stop=[False]
def client(i):
    n=0
    while not stop[0]:
        n+=1; (site/f"p{i}.rs").write_text(page.read_text()+f"\n// {n}\n")
        urllib.request.urlopen(f"http://127.0.0.1:{port}/p{i}?x=7").read()
for i in range(4): threading.Thread(target=client,args=(i,),daemon=True).start()
time.sleep(3)
seen=collections.Counter(); most=collections.Counter()
end=time.time()+10
while time.time()<end:
    kids=[]
    for t in os.listdir(f"/proc/{s.pid}/task"):
        try: kids+=open(f"/proc/{s.pid}/task/{t}/children").read().split()
        except OSError: pass
    for k in kids:
        try:
            tasks=os.listdir(f"/proc/{k}/task")
            names=sorted(open(f"/proc/{k}/task/{t}/comm").read().strip() for t in tasks)
        except OSError: continue
        seen[tuple(names)]+=1
stop[0]=True; time.sleep(0.5); s.terminate(); s.wait()
for k,v in seen.most_common(8): print(v,k)
