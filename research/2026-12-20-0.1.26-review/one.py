import json, sys
sys.path.insert(0, "wt/research/2026-12-20-0.1.26-review")
from rig import Rig
rig = Rig("work/g1", sys.argv[1], sys.argv[2], cache=sys.argv[3]).fresh()
page = 'pub fn run(x: usize) -> String {\n    let guesses = [%s, "/wrong/guess"];\n    std::fs::read_to_string(format!("{}/q.txt", guesses[x])).unwrap()\n}\n' % json.dumps(str(rig.home))
rig.page(page, [])
rig.start()
try:
    for x in (0, 1):
        for name, (status, body) in (("run", rig.run(x)), ("get", rig.got(f"/?x={x}")), ("mcp", rig.mcp("run", {"page": "/", "arguments": {"x": x}})), ("log", rig.posted("log", {"limit": 3}))):
            print(x, name, status, body.replace(str(rig.work), "<work>")[:1500])
finally:
    print(rig.stop())
