import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
MAIN = ROOT / "src/main.rs"

MUTANTS = [
    (
        "every cache inside the served folder refused, also below a first name with a dot",
        "(!name.as_encoded_bytes().starts_with(b\".\")).then(|| {",
        "true.then(|| {",
    ),
    (
        "`..` after a folder that does not exist yet is joined as it is written",
        "        let plain = rest\n            .iter()\n            .all(|part| matches!(part, std::path::Component::Normal(_)));\n",
        "        let plain = !rest.is_empty() || rest.is_empty();\n",
    ),
    (
        "a link on the way that leads to nothing yet is not looked at",
        "        let unseen = rest.first().is_none_or(|first| {\n            fs::symlink_metadata(real.join(first))\n                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)\n        });\n",
        "        let unseen = !rest.is_empty() || rest.is_empty();\n",
    ),
    (
        "no second comparison after the cache folder is made",
        "            Library::crossed(&home, site.folder()).or_else(|| {\n                let _ = fs::create_dir_all(&home);\n                Library::crossed(&home, site.folder())\n            })\n",
        "            Library::crossed(&home, site.folder())\n",
    ),
    (
        "the served folder inside the cache folder is not looked at",
        "        if served.starts_with(&cache) {\n",
        "        if served.starts_with(&cache) && served != served {\n",
    ),
]


class Mutants:
    def __init__(self):
        self.original = MAIN.read_text()

    def run(self):
        print(f"checkout {ROOT}, tests: cargo test --test acceptance -- cache_folder")
        try:
            for label, old, new in MUTANTS:
                if self.original.count(old) != 1:
                    raise SystemExit(f"{label}: the place was found {self.original.count(old)} times")
                MAIN.write_text(self.original.replace(old, new))
                self.tested(label)
        finally:
            MAIN.write_text(self.original)
        self.tested("the code as committed")

    def tested(self, label):
        done = subprocess.run(
            ["cargo", "test", "--test", "acceptance", "--", "cache_folder"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        results = re.findall(r"^test (\S+) \.\.\. (ok|FAILED)$", done.stdout, re.M)
        failed = [name for name, state in results if state == "FAILED"]
        built = "built" if results else "did not build or run:\n" + done.stderr[-1500:]
        print(f"\n{label}: {built}")
        for name, state in results:
            print(f"  {state:6} {name}")
        print(f"  {len(failed)} of {len(results)} failed")


Mutants().run()
