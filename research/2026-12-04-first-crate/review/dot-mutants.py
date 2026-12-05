import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
MAIN = ROOT / "src/main.rs"
FILTERS = ["cache_folder", "cache_path", "written_path_of_the_cache", "names_no_package"]

MUTANTS = [
    (
        "a first name with a dot counts like any other name: every cache inside the served folder is refused",
        "        (!name.as_encoded_bytes().starts_with(b\".\")).then(|| name.to_owned())\n",
        "        Some(name.to_owned())\n",
    ),
    (
        "`..` after a folder that does not exist yet is joined as it is written",
        "                let plain = rest\n                    .iter()\n                    .all(|part| matches!(part, std::path::Component::Normal(_)));\n",
        "                let plain = !rest.is_empty() || rest.is_empty();\n",
    ),
    (
        "a link on the way that leads to nothing yet is taken as a folder that is not there yet",
        "                Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Whereabouts::Untold),\n",
        "                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Whereabouts::Known(\n                    rest.iter().fold(real, |whole, part| whole.join(part)),\n                )),\n",
    ),
    (
        "a folder that appeared between the two looks is not looked at again",
        "            Ok(_) => Err(Whereabouts::Changing),\n        }\n",
        "            Ok(_) => Ok(Whereabouts::Untold),\n        }\n",
    ),
    (
        "an error of the system at a look is reported as a link to nothing",
        "            Err(error) => Ok(Whereabouts::Barred(format!(\"{}: {error}\", next.display()))),\n            Ok(entry) if",
        "            Err(_) => Ok(Whereabouts::Untold),\n            Ok(entry) if",
    ),
    (
        "no second comparison after the cache folder is made",
        "        match served.and_then(|folder| Self::crossed(&kept, folder)) {\n",
        "        match served\n            .and_then(|folder| Self::crossed(&kept, folder))\n            .filter(|_| false)\n        {\n",
    ),
    (
        "the served folder inside the cache folder is not looked at",
        "        if served.starts_with(&cache) {\n",
        "        if served.starts_with(&cache) && served != served {\n",
    ),
    (
        "the written path of the cache folder is used after the check, not the resolved one",
        "            None => Ok(kept),\n",
        "            None => Ok(home),\n",
    ),
    (
        "the written path may lead through the part of the served folder a program can change",
        "                    if Self::open(&entry, served).is_some() {\n",
        "                    if Self::open(&entry, served).is_some() && links > Self::LINKS {\n",
    ),
    (
        "a link on the way is resolved in one step, and the stations of its target are not looked at",
        "                        Ok(target) => {\n                            links += 1;\n                            ahead.extend(parted(&target));\n                        }\n",
        "                        Ok(_) => reached = fs::canonicalize(&entry).unwrap_or(entry),\n",
    ),
    (
        "links that lead to each other are not reported",
        "        if let Passage::Endless(entry) = &walked {\n",
        "        if let Passage::Endless(entry) = &walked\n            && entry.as_os_str().is_empty()\n        {\n",
    ),
    (
        "with the interface on, a path dependency inside the served folder is named like without it",
        "            if pathed && (bare || !inside) {\n",
        "            if pathed && !inside {\n",
    ),
    (
        "the place of a package is compared as cargo writes it, with its links not resolved",
        "            let inside = fs::canonicalize(&place)\n                .is_ok_and(|real| real.starts_with(&grounds.0) || real.starts_with(&grounds.1));\n",
        "            let inside = place.starts_with(root) || place.starts_with(served);\n",
    ),
]


class Mutants:
    def __init__(self):
        self.original = MAIN.read_text()

    def run(self):
        print(f"tests: cargo test --test acceptance -- {' '.join(FILTERS)}")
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
            ["cargo", "test", "--test", "acceptance", "--", *FILTERS],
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
        said = [line for line in (done.stdout + done.stderr).splitlines() if line.startswith("rusterpret: ") or "panicked at" in line]
        for line in dict.fromkeys(said):
            print(f"    {line[:300]}".replace(str(ROOT), "<checkout>"))


Mutants().run()
