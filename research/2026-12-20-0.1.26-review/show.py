import json, sys
wanted = sys.argv[2:]
for line in open(sys.argv[1]):
    label, status, body = line.rstrip("\n").split("\t", 2)
    if label not in wanted:
        continue
    body = json.loads(body)
    try:
        inner = json.loads(body)
        if "result" in inner:
            print(label, status, json.dumps(inner)[:1500])
        else:
            print(label, status, inner.get("status"), "BODY", inner.get("body", "")[:1800], "PRINTED", inner.get("printed", "")[:300], "ERROR", json.dumps(inner.get("error"))[:700])
    except Exception:
        print(label, status, body[:1500])
