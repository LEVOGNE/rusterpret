import re, sys
from collections import Counter


class Paragraphs:
    NUMBER = re.compile(r"\d+(?:,\d{3})*(?:\.\d+)?")
    CODE = re.compile(r"`[^`]*`")

    def __init__(self, root):
        self.root = root

    def key(self, text):
        return Counter(self.NUMBER.findall(self.CODE.sub(" ", text))), Counter(self.CODE.findall(text))

    def pair(self, path):
        text = open(f"{self.root}/{path}", encoding="utf-8").read().replace("\u200e", "")
        parts = text.split("\n\n")
        at = [n for n, part in enumerate(parts) if "`analysis_memory_enforced`" in part and "1048576" in part][0]
        return parts[at] + "\n\n" + parts[at + 1]

    def run(self):
        english = self.key(self.pair("README.md"))
        for language in ["de", "es", "fr", "tr", "ar"]:
            found = self.key(self.pair(f"docs/{language}/README.md"))
            print(language, "README.md", "OK" if found == english else "DIFF")


Paragraphs(sys.argv[1]).run()
