import re, statistics, sys, collections
raw=[l.split("\t") for l in open(sys.argv[1]).read().splitlines()]
client=[float(x) for x in raw[1][2].split()]
jobs=[];cur={}
for name,val,arena in re.findall(r"LAB (\w+) (\d+)(?: cpu\d+ s\d+/\d+ f\d+ a([0-9a-f]+))?", open(sys.argv[2]).read()):
    if name=="idle" and cur: jobs.append(cur); cur={}
    cur[name]=(int(val), arena)
jobs.append(cur)
large=jobs[-300:]
for label, pick in (("slow", lambda x: x>12.5), ("fast", lambda x: x<=11.5)):
    idx=[i for i,x in enumerate(client) if pick(x)]
    print(f"  {label} {len(idx)}: lowered-thread heap {dict(collections.Counter(large[i]['lowered'][1] for i in idx))}, main-thread heap at done {dict(collections.Counter(large[i]['done'][1] for i in idx))}")
