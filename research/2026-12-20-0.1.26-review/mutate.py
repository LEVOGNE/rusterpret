import re
import subprocess
import sys
from pathlib import Path


class Mutations:
    LIST = [
        ("M1 the two branches of the rule for an absolute path swapped",
         "                true => !library,\n                false => !inside,\n",
         "                true => !inside,\n                false => !library,\n"),
        ("M2 a path behind a placeholder counted as written by the page",
         "        let written = named.is_none();\n",
         "        let written = true;\n"),
        ("M3 the placeholder resolved only at the start of a path",
         "        (0..parts.len()).find_map(|from| {\n",
         "        (0..parts.len().min(1)).find_map(|from| {\n"),
        ("M4 the message of an error of a run replaced again",
         "            |text: &str| match mistake.ran {\n                true => text.to_owned(),\n",
         "            |text: &str| match mistake.ran {\n                true => self.hidden(text),\n"),
        ("M5 only the message of a panic left as written (the state of 881fac0)",
         "            |text: &str| match mistake.ran {\n",
         "            |text: &str| match mistake.ran && mistake.trouble == Trouble::Runtime {\n"),
        ("M6 the loader of a crate takes the rule of a page (own left out)",
         "            own: true,\n            ..Snapshot::new(",
         "            own: false,\n            ..Snapshot::new("),
        ("M7 the compiler of a crate keeps the environment of cargo",
         "        command.env_clear().envs(kept).env(Taken::PLACED, &shown);\n",
         "        command.envs(kept).env(Taken::PLACED, &shown);\n"),
        ("M8 the loader of a crate bound to no folder",
         "                (&self.root, &self.folder),\n",
         "                (&self.root, \"\"),\n"),
        ("M9 the loader of a crate lets the whole cargo home through",
         "                (std::slice::from_ref(&self.folder), &self.homes),\n",
         "                (&self.homes, &self.homes),\n"),
        ("M10 the body of a failed run replaced again",
         "                    .response(failure.to_string())\n",
         "                    .response(Control { server: self }.hidden(&failure.to_string()))\n"),
        ("M11 what a run printed replaced again",
         "                    .printing(&run.printed)\n",
         "                    .printing(&self.workshop.veiled(&run.printed))\n"),
        ("M12 an absolute path never refused",
         "        !self.own\n            && path.is_absolute()\n",
         "        !self.own\n            && false\n            && path.is_absolute()\n"),
        ("M13 a variable without a value kept in what the compiler notes for cargo",
         "            .retain(|(name, value)| value.is_some() || Shim::spoken(name.as_str()));\n",
         "            .retain(|(name, value)| value.is_some() || value.is_none() || Shim::spoken(name.as_str()));\n"),
    ]

    def __init__(self, tree, original, out, wanted):
        self.tree = Path(tree)
        self.source = self.tree / "src" / "main.rs"
        self.original = Path(original).read_text()
        self.out = Path(out)
        self.wanted = wanted

    def run(self, name, old, new):
        if self.original.count(old) != 1:
            return f"{name}\tNOT APPLIED: the text is there {self.original.count(old)} times"
        self.source.write_text(self.original.replace(old, new))
        built = subprocess.run(["cargo", "build", "-j", "6"], cwd=self.tree, capture_output=True, text=True)
        if built.returncode != 0:
            return f"{name}\tDOES NOT BUILD: {built.stderr[-400:]!r}"
        test = next(found for found in (self.tree / "target" / "debug").rglob("acceptance-*") if found.is_file() and not found.suffix)
        ran = subprocess.run([str(test), "interface", "--test-threads", "6"], cwd=self.tree, capture_output=True, text=True)
        failed = sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED", ran.stdout, re.M)))
        summary = re.search(r"test result: .*", ran.stdout)
        verdict = f"red ({len(failed)} tests)" if failed else "GREEN"
        return f"{name}\t{verdict}\t{summary.group(0) if summary else 'no summary'}\t{' '.join(failed)}"

    def main(self):
        lines = []
        try:
            for name, old, new in self.LIST:
                if self.wanted and name.split()[0] not in self.wanted:
                    continue
                line = self.run(name, old, new)
                lines.append(line)
                print(line[:400], flush=True)
                self.out.write_text("\n".join(lines) + "\n")
        finally:
            self.source.write_text(self.original)
            subprocess.run(["cargo", "build", "-j", "6"], cwd=self.tree, capture_output=True, text=True)


Mutations(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]).main()
