import os, json, subprocess, time, datetime
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
env=dict(os.environ,CARGO_TERM_COLOR='never',GIT_TERMINAL_PROMPT='0')
def check(args):
    print('$',*args,flush=True)
    try:
        p=subprocess.run(args,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,timeout=25)
        print(p.stderr,end='',flush=True)
        print('exit',p.returncode,flush=True)
        return p.returncode,p.stdout
    except subprocess.TimeoutExpired:
        print('Zeitlimit je Abfrage erreicht',flush=True)
        return 124,''
started=datetime.datetime.fromisoformat(Path('evidence/publication.txt').read_text().splitlines()[0]).timestamp()
for offset in (900,1800,2700):
    due=started+offset
    time.sleep(max(0,due-time.time()))
    print(datetime.datetime.now().astimezone().isoformat(),flush=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        tag = pool.submit(check, ['git','-C','availability','ls-remote','--tags','origin','v0.1.17'])
        crate = pool.submit(check, ['curl','-fsS','--max-time','15','-A','Rusterpret release verification (AZ5)','https://crates.io/api/v1/crates/rusterpret'])
        rc,refs=tag.result()
        code,output=crate.result()
    print(refs or '(kein Tag ausgegeben)',end='\n',flush=True)
    available=False
    if code==0:
        try:
            item=json.loads(output)
            version=item['crate']['max_version']
            print('max_version =',version,flush=True)
            available=version=='0.1.17'
            if not available and tuple(map(int,version.split('-')[0].split('.'))) >= (0,1,17):
                available=any(v['num']=='0.1.17' and not v['yanked'] for v in item['versions'])
                print('0.1.17 verfügbar:',available,flush=True)
        except (ValueError, KeyError) as err:
            print(err,flush=True)
    if rc==0 and available and refs.strip():
        Path('evidence/remote-refs.txt').write_text(refs)
        break
else:
    time.sleep(max(0,started+2700-time.time()))
if not Path('evidence/remote-refs.txt').exists():
    print('45 Minuten erreicht',datetime.datetime.now().astimezone().isoformat(),flush=True)
    raise SystemExit(45)
