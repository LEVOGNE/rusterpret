import re, statistics, sys
raw=[l.split("\t") for l in open(sys.argv[1]).read().splitlines()]
client=[float(x) for x in raw[1][2].split()]
jobs=[];cur={}
for name,val,rest in re.findall(r"LAB (\w+) (\d+)((?: cpu\d+ s\d+/\d+ f\d+)?)", open(sys.argv[2]).read()):
    if name=="idle" and cur: jobs.append(cur); cur={}
    m=re.match(r" cpu(\d+) s(\d+)/(\d+) f(\d+)", rest)
    cur[name]=(int(val),)+(tuple(int(x) for x in m.groups()) if m else ())
jobs.append(cur)
start=len(jobs)-300
rows=[]
for i in range(300):
    j=jobs[start+i]; prev=jobs[start+i-1]
    rows.append(dict(client=client[i], lowered=j["lowered"][0]/1000, run=j["lowered"][2]/1e6, wait=j["lowered"][3]/1e6, faults=j["lowered"][4]-prev["done"][4]))
for label, pick in (("slow", lambda r: r["client"]>12.5), ("fast", lambda r: r["client"]<=11.5)):
    sel=[r for r in rows if pick(r)]
    if sel:
        print(f"  {label} {len(sel)}: " + ", ".join(f"{k} {statistics.median(r[k] for r in sel):.3f}" for k in ("client","lowered","run","wait","faults")))
