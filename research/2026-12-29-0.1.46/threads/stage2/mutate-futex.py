import pathlib
import subprocess
import sys


class Mutations:
    CASES = [
        (
            "a futex without the private flag is taken",
            "        if operation & Host::PRIVATE == 0 {\n            return Err(Fault::Unsupported(format!(\n                \"the operation {operation} of the system call {} without the private flag\",",
            "        if operation & Host::PRIVATE == 0 && operation == u32::MAX {\n            return Err(Fault::Unsupported(format!(\n                \"the operation {operation} of the system call {} without the private flag\",",
        ),
        (
            "a wait without the private flag is read as one without a limit (no other behaviour: the refusal comes first)",
            "                        Host::WAITS => Some((word(self, 4)?, word(self, 6)? as u32)),",
            "                        Host::WAITS | Host::WAIT => Some((word(self, 4)?, word(self, 6)? as u32)),",
        ),
        (
            "a wait with no bit waits",
            "                if bits == 0 || address % Host::WORD != 0 {",
            "                if address % Host::WORD != 0 {",
        ),
        (
            "a wait on an address that is not aligned waits",
            "                if bits == 0 || address % Host::WORD != 0 {",
            "                if bits == 0 {",
        ),
        (
            "a wake on an address that is not aligned answers the number",
            "            (Host::WAKE, _) => {\n                if address % Host::WORD != 0 {",
            "            (Host::WAKE, _) => {\n                if address % Host::WORD != 0 && address == 0 {",
        ),
        (
            "the word is compared before the bits and the address are checked",
            "                if bits == 0 || address % Host::WORD != 0 {",
            "                if (bits == 0 || address % Host::WORD != 0)\n                    && self.read(Self::place(address & !3), 4, false)? as u32 == value as u32\n                {",
        ),
    ]

    def __init__(self, root):
        self.root = pathlib.Path(root)
        self.source = self.root / "src" / "main.rs"

    def test(self):
        done = subprocess.run(
            ["cargo", "test", "--test", "acceptance", "--", "a_futex_called_by_hand", "the_limits_of_threads"],
            cwd=self.root,
            capture_output=True,
            text=True,
        )
        lines = [line for line in (done.stdout + done.stderr).splitlines() if "FAILED" in line or line.startswith("test result") or line.startswith("error")]
        return " | ".join(lines)

    def run(self):
        original = self.source.read_text()
        try:
            for number, (name, old, new) in enumerate(self.CASES):
                if original.count(old) != 1:
                    print(f"{number} {name}: pattern found {original.count(old)} times", flush=True)
                    continue
                self.source.write_text(original.replace(old, new))
                print(f"{number} {name}: {self.test()}", flush=True)
        finally:
            self.source.write_text(original)


Mutations(sys.argv[1]).run()
