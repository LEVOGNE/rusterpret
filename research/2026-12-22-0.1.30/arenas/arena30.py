import os, subprocess, sys, threading, time, urllib.request
from pathlib import Path
work=Path(sys.argv[1]); port=int(sys.argv[2]); program=sys.argv[3]; seconds=float(sys.argv[4])
site=work/"site"; site.mkdir(parents=True, exist_ok=True)
page=Path(os.environ["TMPDIR"])/"wt/tests/programs/abstractions.rs"
for i in range(4): (site/f"p{i}.rs").write_text(page.read_text())
env={k:v for k,v in os.environ.items() if not k.startswith(("RUSTERPRET_","CARGO_","RUSTC"))}
env["RUSTERPRET_CACHE"]=os.environ["TMPDIR"]+"/pub029/cache"
log=work/"server.txt"
s=subprocess.Popen([program,"serve",".","--port",str(port)],cwd=site,stdout=open(log,"w"),stderr=subprocess.STDOUT,env=env)
try:
    while "\nhttp://" not in log.read_text(): time.sleep(0.05)
    stop=[False]; count=[0]
    def client(i):
        n=0
        while not stop[0]:
            n+=1; (site/f"p{i}.rs").write_text(page.read_text()+f"\n// {n}\n")
            urllib.request.urlopen(f"http://127.0.0.1:{port}/p{i}?x=7").read(); count[0]+=1
    ths=[threading.Thread(target=client,args=(i,),daemon=True) for i in range(4)]
    for t in ths: t.start()
    known={}; events=[]
    end=time.time()+seconds
    while time.time()<end:
        kids=[]
        for t in os.listdir(f"/proc/{s.pid}/task"):
            try: kids+=open(f"/proc/{s.pid}/task/{t}/children").read().split()
            except OSError: pass
        for k in kids:
            try:
                maps=open(f"/proc/{k}/maps").read().splitlines()
                tasks=sorted(open(f"/proc/{k}/task/{t}/comm").read().strip() for t in os.listdir(f"/proc/{k}/task"))
            except OSError: continue
            heaps=set()
            for line in maps:
                a,b=line.split()[0].split("-"); a=int(a,16); b=int(b,16)
                if a % (64<<20)==0 and (b-a)<=(64<<20) and line.split()[1] in ("rw-p",) and len(line.split())<6: heaps.add(a)
            old=known.get(k,set())
            new=heaps-old
            if old and new: events.append((round(time.time(),4),k,len(heaps),count[0],tasks))
            known[k]=heaps|old
    stop[0]=True
    print("arena counts per worker at the end:", {k:len(v) for k,v in known.items()}, "requests", count[0])
    for e in events: print(e)
finally:
    s.terminate(); s.wait()
