import pathlib
import shutil
import subprocess
import sys


class Mutations:
    CASES = [
        (
            "R1 Crates::relocked, the guards (link, may not be written) are not looked at after cargo changed the lockfile",
            "        if !sure || failure.is_some() {\n            match (writable(), failure.clone()) {",
            "        if false {\n            match (writable(), failure.clone()) {",
        ),
        (
            "R2 Crates::spare, a local package of the lockfile is looked up in the plan by its name only",
            "                Graph::text(package.get(\"name\")) == name\n                    && Graph::text(package.get(\"version\")) == version",
            "                Graph::text(package.get(\"name\")) == name\n                    && (true || Graph::text(package.get(\"version\")) == version)",
        ),
        (
            "R3 Crates::build, a failure of cargo without a lockfile is reported in the old words also when cargo wrote one",
            "                Err((trouble, report)) if root.join(Self::LOCK).is_file() => {\n                    return failed(trouble, report);\n                }\n",
            "",
        ),
        (
            "R4 Crates::spare, an entry of the lockfile it cannot read is taken for one that fits",
            "            let (Some(name), Some(version)) = (name, version) else {\n                return true;\n            };",
            "            let (Some(name), Some(version)) = (name, version) else {\n                continue;\n            };",
        ),
        (
            "R5 Crates::build, the manifest of a library that is not built is read with fs::read, not bound to the served folder",
            "            let read = Files::bound(&ground, &ground.join(folder).join(Self::MANIFEST))\n                .and_then(|mut file| file.read_to_end(&mut bytes));\n            if let Err(error) = read {\n                return failed(\n                    Trouble::Diagnostic,\n                    format!(\n                        \"rusterpret: the manifest of the local library {} cannot be read: {error}. {}\\n\",\n                        folder.display(),",
            "            let read = fs::read(ground.join(folder).join(Self::MANIFEST)).map(|found| bytes = found);\n            if let Err(error) = read {\n                return failed(\n                    Trouble::Diagnostic,\n                    format!(\n                        \"rusterpret: the manifest of the local library {} cannot be read: {error}. {}\\n\",\n                        folder.display(),",
        ),
        (
            "R6 Crates::relocked, a lockfile cargo left as it was is reported as fitting also when cargo failed",
            "            return failure.map_or(Ok(None), Err);",
            "            return Ok(None);",
        ),
    ]

    def __init__(self, tree, saved):
        self.tree = pathlib.Path(tree)
        self.source = self.tree / "src" / "main.rs"
        self.saved = pathlib.Path(saved)

    def run(self):
        original = self.saved.read_text()
        for label, before, after in self.CASES:
            if original.count(before) != 1:
                print(f"MUTATION {label}: the place is there {original.count(before)} times, not run", flush=True)
                continue
            self.source.write_text(original.replace(before, after))
            done = subprocess.run(
                ["cargo", "test", "-j", "6", "--test", "acceptance", "--", "tangle_", "lockfile", "another_target", "--skip", "probe_", "--test-threads", "4"],
                cwd=self.tree,
                capture_output=True,
                text=True,
            )
            lines = (done.stdout + done.stderr).splitlines()
            failed = [line for line in lines if line.startswith("test ") and "FAILED" in line]
            result = [line for line in lines if "test result" in line or line.startswith("error[")]
            print(f"MUTATION {label}: exit {done.returncode}", flush=True)
            for line in result[:4] + failed[:12]:
                print(f"   {line[:400]}", flush=True)
        shutil.copyfile(self.saved, self.source)
        print("source put back", flush=True)


Mutations(sys.argv[1], sys.argv[2]).run()
