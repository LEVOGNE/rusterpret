import json
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path


class Entry:
    def __init__(self, binary, tree, cache):
        self.binary, self.tree, self.cache = binary, Path(tree), cache
        entry = json.loads((self.tree / "server.json").read_text())
        self.verb, self.folder, self.port = entry["packages"][0]["packageArguments"]

    def asked(self, arguments, folder):
        process = subprocess.Popen(
            [self.binary, *arguments], cwd=folder, env=dict(os.environ, RUSTERPRET_CACHE=self.cache),
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
        )
        process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "about", "arguments": {}}}) + "\n")
        process.stdin.flush()
        about = json.loads(process.stdout.readline())["result"]["structuredContent"]
        body = urllib.request.urlopen(f"{about['address']}double?x=21", timeout=30).read().decode()
        process.stdin.close()
        process.wait(timeout=30)
        shown = about["serving"].replace(str(folder), "<folder>")
        port = about["address"].rsplit(":", 1)[1].strip("/")
        return f"serving {shown}, address with a port {'picked by the system' if port != '0' else '0'}, /double?x=21 answers {body}, exit {process.returncode}"

    def main(self):
        site = Path(tempfile.mkdtemp(dir=os.environ["TMPDIR"], prefix="readme-entry-")) / "site"
        shutil.copytree(self.tree / "examples/site", site)
        name, value = self.port["name"], self.port["value"]
        apart = [self.verb["value"], str(site), name, value]
        joined = [self.verb["value"], self.folder["default"], f"{name}={value}"]
        print(f"rusterpret {self.verb['value']} <folder> {name} {value}: {self.asked(apart, self.tree)}")
        print(f"rusterpret {' '.join(joined)} in <folder>: {self.asked(joined, site)}")
        refused = subprocess.run([self.binary, "serve", str(site), "--api=true"], capture_output=True, text=True)
        print(f"rusterpret serve <folder> --api=true: exit {refused.returncode}, {refused.stderr.splitlines()[0][:40]}")


Entry(*sys.argv[1:4]).main()
