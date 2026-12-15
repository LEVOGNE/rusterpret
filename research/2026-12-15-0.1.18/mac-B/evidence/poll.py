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
    if due < time.time():
        continue
    time.sleep(max(0,due-time.time()))
    print(datetime.datetime.now().astimezone().isoformat(),flush=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        tag = pool.submit(check, ['git','-C','availability','ls-remote','--tags','origin','v0.1.17','v0.1.18'])
        crate = pool.submit(check, ['curl','-fsS','--max-time','15','-A','Rusterpret release verification (AZ5)','https://crates.io/api/v1/crates/rusterpret'])
        rc,refs=tag.result()
        code,output=crate.result()
    print(refs or '(kein Tag ausgegeben)',end='\n',flush=True)
    releases = ('0.1.17', '0.1.18')
    versions = set()
    if code == 0:
        try:
            item = json.loads(output)
            print('max_version =', item['crate']['max_version'], flush=True)
            versions = {v['num'] for v in item['versions'] if not v['yanked']}
        except (ValueError, KeyError) as err:
            print(err, flush=True)
    by_ref = dict(row.split()[::-1] for row in refs.splitlines() if row.strip())
    ready = True
    for release in releases:
        present = release in versions
        tagged = rc == 0 and f'refs/tags/v{release}' in by_ref
        print(f'{release}: crates.io={present}, Git-Tag={tagged}', flush=True)
        ready = ready and present and tagged
    if ready:
        Path('evidence/remote-refs.txt').write_text(refs)
        break
else:
    time.sleep(max(0,started+2700-time.time()))
if not Path('evidence/remote-refs.txt').exists():
    print('45 Minuten erreicht',datetime.datetime.now().astimezone().isoformat(),flush=True)
    raise SystemExit(45)
