import json
import re
import sys
import textwrap
from pathlib import Path


class Wording:
    BLOCKS = {1: "intro", 3: "phases", 5: "requests", 23: "crates", 26: "install"}
    LAST = 33
    ENVIRONMENT = (
        ("2,528,600", "2,592,016"),
        ("873a999", "{commit}"),
        ("2,471,544", "2,528,664"),
        ("2026-12-19", "2026-12-20"),
        ("14:25", "13:56"),
        ("15:19", "14:49"),
        ("125", "100"),
    )
    STARTS = (("0.1.23", "interface", "268", "99 {to} 103"), ("0.1.23", "plain", "101", "100 {to} 103"), ("0.1.24", "interface", "267", "197 {to} 213"), ("0.1.24", "plain", "279", "100 {to} 108"))

    @classmethod
    def table(cls, texts, word):
        lines = ["| " + " | ".join(texts["again_table"]) + " |", "| --- | --- | ---: | ---: |"]
        for program, mode, first, later in cls.STARTS:
            lines.append(f"| {program} | {texts['again_modes'][mode]} | {first} | {later.format(to=word)} |")
        return "\n".join(lines)

    @classmethod
    def main(cls):
        commit = sys.argv[1]
        words = {"": "to", "de": "bis", "es": "a", "fr": "à", "tr": "ila", "ar": "إلى"}
        here = Path(__file__).resolve().parent / "texts"
        for language, word in words.items():
            texts = json.loads((here / f"{language or 'en'}.json").read_text())
            path = Path("BENCHMARKS.md") if not language else Path("docs") / language / "BENCHMARKS.md"
            text = path.read_text()
            start = text.index("\n## 0.1.23") + 1
            end = text.index("\n## 0.1.22", start) + 1
            blocks = text[start:end].split("\n\n")[: cls.LAST]
            shifted = [block.replace("0.1.23", "\0").replace("0.1.22", "0.1.23").replace("\0", "0.1.24") for block in blocks]
            for old, new in cls.ENVIRONMENT:
                if shifted[2].count(old) != 1:
                    raise RuntimeError(f"{path}: {old} stands {shifted[2].count(old)} times in the table of the environment")
                shifted[2] = shifted[2].replace(old, new.format(commit=commit))
            wrapped = lambda prose: prose if language == "ar" else "\n".join(textwrap.wrap(prose, 100, break_long_words=False, break_on_hyphens=False))
            for index, name in cls.BLOCKS.items():
                shifted[index] = wrapped(texts[name].format(commit=commit))
            shifted += [texts["again_head"], wrapped(texts["again"]), cls.table(texts, word)]
            path.write_text(text[:start] + "\n\n".join(shifted) + "\n\n" + text[start:])


Wording.main()
