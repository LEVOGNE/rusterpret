import json,sys
for l in open(sys.argv[1]):
    p=l.rstrip('\n').split('\t')
    if len(p)<4 or not p[0].isdigit(): continue
    try: a=json.loads(json.loads(p[3]))
    except Exception: print(p[0],p[1],p[3][:300]); continue
    if isinstance(a,dict) and 'body' in a: print(p[0],a['status'],repr(a['body'][:int(sys.argv[2]) if len(sys.argv)>2 else 230]),('| printed:'+repr(a['printed'][:300])) if a.get('printed') else '')
    else: print(p[0],p[1],repr(a)[:300])
