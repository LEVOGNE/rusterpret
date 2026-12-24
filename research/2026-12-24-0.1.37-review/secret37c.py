import json, os, signal, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from secret37 import Secret, TOKEN
s = Secret(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
base = s.work / "plain"; site = base / "site"; cache = site / ".c"
left = s.holding(cache)[0].relative_to(site)
for api in (False, True):
    for target in (str(left), str(s.holding(cache)[0])):
        (site / "index.rs").write_text('pub fn run() -> String {\n    match std::fs::read_to_string("' + target + '") {\n        Ok(text) => text,\n        Err(error) => format!("refused: {error}"),\n    }\n}\n')
        server, log = s.start(base, site, cache, api)
        if api:
            status, body = s.api("run", {"page": "/"})
        else:
            got = []; s.get("/", got); status, body = got[0]
        s.stop(server, signal.SIGTERM)
        print(f"{'--api' if api else 'plain'} page reads {'relative' if not target.startswith('/') else 'absolute'}: {status} {'TOKEN SHOWN' if TOKEN in str(body) else 'no token'} {str(body)[:200]}")
