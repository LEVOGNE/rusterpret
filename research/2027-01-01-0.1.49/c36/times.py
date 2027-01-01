import re,sys
class Times:
    LINE=re.compile(r'^test (\S+) \.\.\. (ok|FAILED) <([0-9.]+)s>',re.M)
    SEARCH=re.compile(r'read_dir\((?:Live|Self)::CACHE\)')
    HEAD=re.compile(r'^#\[test\]\n(?:#\[[^\n]*\]\n)*fn ([a-z0-9_]+)\(',re.M)
    def __init__(self,tests):
        text=open(tests).read(); heads=list(self.HEAD.finditer(text))
        self.searching={h.group(1) for i,h in enumerate(heads) if self.SEARCH.search(text[h.start():heads[i+1].start() if i+1<len(heads) else len(text)])}
    def read(self,path):
        return {name:float(s) for name,_,s in self.LINE.findall(open(path).read())}
    def run(self,paths):
        runs=[self.read(p) for p in paths]
        for p,r in zip(paths,runs):
            inside=sum(v for k,v in r.items() if k in self.searching); rest=sum(v for k,v in r.items() if k not in self.searching)
            print(f"{p}: {len(r)} tests, sum of times {sum(r.values()):.0f} s; {sum(1 for k in r if k in self.searching)} tests whose own body searches the cache: {inside:.0f} s; the others: {rest:.0f} s; median {sorted(r.values())[len(r)//2]:.2f} s")
        if len(runs)>1:
            first,last=runs[0],runs[-1]
            grown=sorted(((last[k]-first[k],k) for k in first if k in last),reverse=True)
            print("largest growth from the first to the last, seconds:")
            for d,k in grown[:15]: print(f"  {d:+8.1f}  {first[k]:7.1f} -> {last[k]:7.1f}  {'S ' if k in self.searching else '  '}{k}")
            ratios=sorted(last[k]/first[k] for k in first if k in last and first[k]>=1)
            print(f"ratio last/first over {len(ratios)} tests of at least 1 s: median {ratios[len(ratios)//2]:.2f}, lower quarter {ratios[len(ratios)//4]:.2f}, upper quarter {ratios[3*len(ratios)//4]:.2f}")
Times(sys.argv[1]).run(sys.argv[2:])
