import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Guess:
    OPERATIONS = [
        ("read", 'std::fs::read_to_string(format!("{g}/q.txt")).map(|_| ())'),
        ("metadata", "std::fs::metadata(g).map(|_| ())"),
        ("list", "std::fs::read_dir(g).map(|_| ())"),
        ("start", 'std::process::Command::new(format!("{g}/bin/tool")).status().map(|_| ())'),
        ("enter", "std::env::set_current_dir(g)"),
        ("create", 'std::fs::File::create(format!("{g}/w.txt")).map(|_| ())'),
        ("link", 'std::fs::read_link(format!("{g}/l")).map(|_| ())'),
        ("remove", 'std::fs::remove_file(format!("{g}/r")).map(|_| ())'),
        ("rename", 'std::fs::rename(format!("{g}/a"), "b.txt")'),
        ("socket", 'std::os::unix::net::UnixStream::connect(format!("{g}/s")).map(|_| ())'),
        ("panic", 'Err(std::io::Error::other(format!("{g}/p.rs:1:1")))'),
        ("exists", "std::fs::exists(g).map(|_| ())"),
        ("canonical", "std::fs::canonicalize(g).map(|_| ())"),
    ]

    def __init__(self, work, binary, port, cache, out):
        self.rig = Rig(work, binary, port, cache=cache).fresh()
        self.out = Path(out)

    def main(self):
        rig = self.rig
        needles = rig.needles()
        guesses = [str(rig.home), str(rig.home) + "-wrong", needles["toolchain"], needles["toolchain"] + "-wrong", str(rig.cache), str(rig.cache) + "-wrong"]
        arms = "".join(f"        {index} => {body},\n" for index, (_, body) in enumerate(self.OPERATIONS))
        listed = ", ".join(json.dumps(guess) for guess in guesses)
        page = (
            "pub fn run(x: usize) -> String {\n"
            f"    let guesses = [{listed}];\n"
            "    let g = guesses[x % 10];\n"
            "    let done: std::io::Result<()> = match x / 10 {\n"
            f"{arms}        _ => Ok(()),\n"
            "    };\n"
            '    done.unwrap();\n    String::from("done")\n}\n'
        )
        rig.page(page, [])
        print("server", rig.start(), flush=True)
        rows = []
        try:
            for index, (name, _) in enumerate(self.OPERATIONS):
                for guess in range(len(guesses)):
                    x = index * 10 + guess
                    channels = {
                        "run": rig.run(x)[1],
                        "get": rig.got(f"/?x={x}")[1],
                        "mcp": rig.mcp("run", {"page": "/", "arguments": {"x": x}})[1],
                    }
                    log = rig.posted("log", {"limit": 12})[1]
                    channels["log"] = log
                    for channel, text in channels.items():
                        marks = [mark for mark in ("<cargo-home>", "<toolchain>", "<cache>") if mark in text]
                        raw = guesses[guess].removesuffix("-wrong") in text
                        rows.append((name, guess, channel, ",".join(marks) or "-", "raw" if raw else "-"))
                    if guess == 0:
                        try:
                            inner = json.loads(channels["run"])
                            rows.append((name, guess, "sample", str(inner.get("status")), json.dumps(inner.get("error", {}))[:400] + " BODY " + inner.get("body", "")[:300]))
                        except ValueError:
                            pass
        finally:
            print(rig.stop())
        self.out.write_text("".join("\t".join(str(cell) for cell in row) + "\n" for row in rows).replace(str(rig.work), "<work>").replace(needles["toolchain"], "<real toolchain>").replace(str(rig.cache), "<real cache>"))
        for name, _ in self.OPERATIONS:
            line = []
            for guess in range(len(guesses)):
                marks = sorted({f"{row[2]}:{row[3]}" for row in rows if row[0] == name and row[1] == guess and row[2] != "sample" and row[3] != "-"})
                line.append("+".join(marks) or "raw only")
            print(f"{name}\tright home [{line[0]}]\twrong home [{line[1]}]\tright toolchain [{line[2]}]\twrong [{line[3]}]\tright cache [{line[4]}]\twrong [{line[5]}]")


Guess(*sys.argv[1:6]).main()
