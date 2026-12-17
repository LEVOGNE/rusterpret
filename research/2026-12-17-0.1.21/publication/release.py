import json
import sys
import urllib.request
from pathlib import Path


class Release:
    API = "https://api.github.com/repos/LEVOGNE/rusterpret/releases"

    def __init__(self, token, tag, notes):
        self.token = Path(token).read_text().strip()
        self.tag = tag
        self.notes = Path(notes).read_text()

    def create(self):
        payload = {"tag_name": self.tag, "name": f"Rusterpret {self.tag.lstrip('v')}", "body": self.notes, "draft": False, "prerelease": False}
        request = urllib.request.Request(self.API, data=json.dumps(payload).encode(), method="POST")
        request.add_header("Authorization", f"Bearer {self.token}")
        request.add_header("Accept", "application/vnd.github+json")
        request.add_header("User-Agent", "release-script")
        answer = json.loads(urllib.request.urlopen(request, timeout=60).read())
        print(answer["html_url"], answer["tag_name"], answer["name"])


Release(*sys.argv[1:4]).create()
