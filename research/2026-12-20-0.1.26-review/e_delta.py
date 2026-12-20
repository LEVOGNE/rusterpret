import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Delta:
    OPERATIONS = [
        ("read", 'std::fs::read_to_string(format!("{g}/q.txt")).map(|_| ())'),
        ("metadata", "std::fs::metadata(g).map(|_| ())"),
        ("list", "std::fs::read_dir(g).map(|_| ())"),
        ("enter", "std::env::set_current_dir(g)"),
        ("create", 'std::fs::File::create(format!("{g}/w.txt")).map(|_| ())'),
        ("link", 'std::fs::read_link(format!("{g}/l")).map(|_| ())'),
        ("remove", 'std::fs::remove_file(format!("{g}/r")).map(|_| ())'),
        ("rename", 'std::fs::rename(format!("{g}/a"), "b.txt")'),
        ("exists", "std::fs::exists(g).map(|_| ())"),
        ("canonical", "std::fs::canonicalize(g).map(|_| ())"),
        ("panic", 'Err(std::io::Error::other(format!("{g}/p.rs:1:1")))'),
        ("print", '{ println!("P[{g}/]"); eprintln!("E[{g}/]"); Err(std::io::Error::other("printed")) }'),
    ]

    def __init__(self, work, binary, port, cache, out):
        self.rig = Rig(work, binary, port, cache=cache).fresh()
        self.out = Path(out)
        self.notes = []

    def main(self):
        rig = self.rig
        needles = rig.needles()
        rights = [str(rig.home), needles["toolchain"], str(rig.cache), str(rig.home / "vendor" / "leaf-0.1.0")]
        guesses = []
        for right in rights:
            guesses += [right, right[:-1] + ("X" if right[-1] != "X" else "Y")]
        relatives = ["../home", "../homX", "tohome", "tohomX", "tooutside/secret.txt", "tooutside/secreX.txt", "../outside/secret.txt", "../outside/secreX.txt"]
        guesses += relatives
        rig.crate("leaf", {"src/lib.rs": 'pub fn got() -> String { String::from("leaf") }\n'})
        arms = "".join(f"        {index} => {body},\n" for index, (_, body) in enumerate(self.OPERATIONS))
        listed = ", ".join(json.dumps(guess) for guess in guesses)
        page = (
            "pub fn run(x: usize) -> String {\n"
            f"    let guesses = [{listed}];\n"
            "    let g = guesses[x % 100];\n"
            "    let done: std::io::Result<()> = match x / 100 {\n"
            f"{arms}        _ => Ok(()),\n"
            "    };\n"
            '    done.unwrap();\n    leaf::got()\n}\n'
        )
        rig.page(page, ["leaf"])
        (rig.work / "outside").mkdir(exist_ok=True)
        (rig.work / "outside" / "secret.txt").write_text("OUTSIDE-SECRET-7788\n")
        os.symlink(rig.home, rig.site / "tohome")
        os.symlink(rig.work / "homX", rig.site / "tohomX")
        os.symlink(rig.work / "outside", rig.site / "tooutside")
        print("server", rig.start(), flush=True)
        lines = []
        marks = ("<cargo-home>", "<toolchain>", "<cache>", "<outside>")
        try:
            for index, (name, _) in enumerate(self.OPERATIONS):
                pairs = []
                for guess in range(len(guesses)):
                    x = index * 100 + guess
                    run = rig.run(x)[1]
                    got = rig.got(f"/?x={x}")[1]
                    mcp = rig.mcp("run", {"page": "/", "arguments": {"x": x}})[1]
                    log = rig.posted("log", {"limit": 4})[1]
                    inner = json.loads(run)
                    message = (inner.get("error") or {}).get("message", "")
                    body = inner.get("body", "")
                    placed = [f"{channel}:{mark}" for channel, text in (("run", run), ("get", got), ("mcp", mcp), ("log", log)) for mark in marks if mark in text]
                    whole = "\x00".join((run, got, mcp)).replace(guesses[guess], "GUESS")
                    pairs.append((guesses[guess], whole, placed, message in body, inner.get("status"), message))
                for first in range(0, len(guesses), 2):
                    right, wrong = pairs[first], pairs[first + 1]
                    same = right[1] == wrong[1]
                    if not same:
                        at = next((i for i, (a, b) in enumerate(zip(right[1], wrong[1])) if a != b), 0)
                        self.notes.append(f"{name} {right[0][-24:]}: {right[1][max(0, at - 150):at + 60]!r} |against| {wrong[1][max(0, at - 30):at + 60]!r}")
                    shown = right[5].replace(str(rig.work), "<work>").replace(needles["toolchain"], "<real toolchain>")[:150]
                    lines.append(f"{name}\t{right[0].replace(str(rig.work), '<work>').replace(needles['toolchain'], '<real toolchain>')}\tstatus {right[4]}/{wrong[4]}\tright and wrong the same apart from the guess: {same}\tplaceholders: {right[2] + wrong[2] or 'none'}\tmessage inside body: {right[3]}\t{shown}")
        finally:
            print(rig.stop())
        self.out.write_text("\n".join(lines) + "\n")
        bad = [line for line in lines if "same apart from the guess: False" in line or "placeholders: [" in line or "inside body: False" in line]
        print(f"{len(lines)} pairs, {len(bad)} with a difference, a placeholder or a message unlike the body")
        print("\n".join(line[:330] for line in bad[:6]))
        print("\n".join(note[:700] for note in self.notes[:5]))


Delta(*sys.argv[1:6]).main()
