exec(open('h2.py').read().split('for mix in [False,True]')[0])
for api in [False,True]:
 case='staged'+str(api); d=r/case/'cache'/('0.1.32-2-nightly-2026-11-14-aarch64-apple-darwin'+('-placed' if api else ''));d.mkdir(parents=True)
 with sp.Popen([sys.executable,'-c','import sys,fcntl,select;f=open(sys.argv[1],"w");fcntl.flock(f,fcntl.LOCK_EX);print("ready",flush=True);select.select([sys.stdin],[],[],45)',str(d/'lock')],stdin=sp.PIPE,stdout=sp.PIPE) as lock:
  assert lock.stdout.readline()==b'ready\n'
  with server(case,case,22296,api,3) as s:
   bound(s)
   while 'http://127.0.0.1:22296/' not in (o/(case+'.operator')).read_text():
    assert clock()-s[2]<12
    time.sleep(.01)
   print('announced',s[0].pid,round(clock()-s[2],3))
   ask(s)
   if api:ask(s,True)
   lock.stdin.close();lock.wait()
   for attempt in range(4):
    code,body=ask(s)
    if code==200:break
   if code!=200:
    with server(case+'-aux',case,22297,api) as aux:bound(aux);ask(aux);ask(s)
