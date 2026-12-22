import json
from pathlib import Path
import re

raw = Path("raw")
files = ("index.rs:16:14", "mylib/src/lib.rs:7:5", "mylib/src/lib.rs:2:1")
response_files = ("mylib/src/lib.rs:3:5", files[1], "mylib/src/lib.rs:3:5")
text = "F8 local panic"
def read(name):
    return json.loads((raw / f"{name}.json").read_text())

def panic(data):
    m = re.search(r"panicked at ([^\n]+):\n([^\n]+)", data)
    assert m, data
    return m.groups()

def hook(i):
    return "F8HOOK|" + files[i].replace(":", "|") + "|" + text

for i in range(3):
    native = read(f"native-{i}")
    assert native["status"] == 101 and panic(native["stderr"]) == (files[i], text)
    caught = read(f"native-{i+3}")
    assert caught["status"] == 0 and caught["stdout"].splitlines() == [hook(i), "caught"]
    for version in ("candidate", "published"):
        http = read(f"{version}-http-{i}")
        api = read(f"{version}-api-{i}")
        body = json.loads(api["body"])
        assert (http["status"], api["status"], body["status"]) == (500, 200, 500)
        for response in (http, body):
            assert response["headers"]["X-Rusterpret-Error"] == "runtime"
            assert response["headers"]["X-Rusterpret-Error-Kind"] == "panic"
            assert panic(response["body"]) == (response_files[i], text)
        name, line, col = response_files[i].split(":")
        assert body["error"]["location"] == dict(file=name, line=int(line), column=int(col))
        assert panic(body["printed"]) == (files[i], text)
        srv = (raw / f"{version}-http-server.log").read_text()
        assert (files[i], text) in re.findall(r"panicked at ([^\n]+):\n([^\n]+)", srv)
        assert hook(i) in srv.splitlines()
        assert read(f"{version}-http-{i+3}")["status"] == 200
        assert read(f"{version}-http-{i+3}")["body"].strip() == "caught"
        api_caught = read(f"{version}-api-{i+3}")
        caught_body = json.loads(api_caught["body"])
        assert (api_caught["status"], caught_body["status"]) == (200, 200)
        assert caught_body["body"] == "caught" and caught_body["printed"].strip() == hook(i)
for version in ("candidate", "published"):
    for mode in ("http", "api"):
        name = f"{version}-{mode}"
        assert "Rest-PIDs []\nListener keiner" in (raw / f"{name}-cleanup.txt").read_text()
        assert "127.0.0.1:24740 (LISTEN)" in (raw / f"{name}-listener.txt").read_text()
print("6 native Ergebnisse, 24 HTTP/API-Antworten und 4 Prozessabschlüsse wie im Bericht belegt.")
