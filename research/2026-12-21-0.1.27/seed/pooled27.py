import collections, statistics, sys
pooled=collections.defaultdict(list)
for path in sys.argv[1:]:
    for line in open(path):
        tag,page,vals=line.rstrip("\n").split("\t")
        pooled[(path.rsplit("/",1)[-1], tag, page)].extend(float(x) for x in vals.split())
print("file\tprogram\tpage\trequests\tmedian ms\tp95 ms\tp99 ms\thighest ms")
for (name,tag,page),v in sorted(pooled.items()):
    v.sort(); n=len(v)
    print(f"{name}\t{tag}\t{page}\t{n}\t{statistics.median(v):.3f}\t{v[int(n*0.95)-1]:.3f}\t{v[int(n*0.99)-1]:.3f}\t{v[-1]:.3f}")
