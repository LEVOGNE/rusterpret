import re, statistics, sys
raw=[l.split("\t") for l in open(sys.argv[1]).read().splitlines()]
client=[float(x) for x in raw[1][2].split()]
jobs=[];cur={}
for name,val in re.findall(r"LAB (\w+) (\d+)", open(sys.argv[2]).read()):
    if name=="idle" and cur: jobs.append(cur); cur={}
    cur[name]=int(val)
jobs.append(cur)
large=jobs[-300:]
for label, pick in (("slow", lambda x: x>12.5), ("fast", lambda x: x<=11.5)):
    idx=[i for i,x in enumerate(client) if pick(x)]
    if idx:
        print(f"  {label} {len(idx)}: " + ", ".join(f"{k} {statistics.median(large[i].get(k,0) for i in idx)}" for k in ("idle","parsed","lowered","freqparsed","freqlowered")))
