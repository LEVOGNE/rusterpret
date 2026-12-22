import json
import os
import re
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from any30 import Any


class Guess:
    def __init__(self, root, work, port):
        self.project = Any(root, work)
        self.port = port

    def call(self, target, data=None):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{target}", data=json.dumps(data).encode() if data is not None else None, headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=180) as reply:
                return reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()

    def asked(self, page):
        get = self.call(f"/{page}?x=1")
        run = self.call("/.rusterpret/api/run", {"page": f"/{page}", "arguments": {"x": 1}})
        describe = self.call("/.rusterpret/api/describe", {"page": f"/{page}"})
        mcp = self.call("/.rusterpret/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "run", "arguments": {"page": f"/{page}", "arguments": {"x": 1}}}})
        return {"get": get, "run": run, "describe": describe, "mcp": mcp}

    def pages(self, name, right, wrong, file_right, file_wrong):
        made = {}
        for tag, folder, file in (("right", right, file_right), ("wrong", wrong, file_wrong)):
            made[f"g_error_{name}_{tag}"] = f'compile_error!("{folder}/x");\npub fn run(x: i32) -> i32 {{\n    x\n}}\n'
            made[f"g_panic_{name}_{tag}"] = f'pub fn run(x: i32) -> i32 {{\n    if x > 0 {{\n        panic!("{folder}/x");\n    }}\n    x\n}}\n'
            made[f"g_print_{name}_{tag}"] = f'pub fn run(x: i32) -> String {{\n    println!("{folder}/x");\n    eprintln!("{folder}/y");\n    format!("{folder}/z {{x}}")\n}}\n'
            made[f"g_text_{name}_{tag}"] = f'pub fn run(x: i32) -> usize {{\n    include_str!("{file}").len() + x as usize\n}}\n'
            made[f"g_bytes_{name}_{tag}"] = f'pub fn run(x: i32) -> usize {{\n    include_bytes!("{file}").len() + x as usize\n}}\n'
            made[f"g_mod_{name}_{tag}"] = f'#[path = "{file}"]\nmod inner;\n\npub fn run(x: i32) -> i32 {{\n    x\n}}\n'
            made[f"g_quoted_{name}_{tag}"] = f'pub fn run(x: i32) -> i32 {{\n    let text: i32 = "{folder}/x";\n    x\n}}\n'
            made[f"g_warned_{name}_{tag}"] = f'pub fn run(x: i32) -> i32 {{\n    let unused = "{folder}/x";\n    x\n}}\n'
        return made

    @staticmethod
    def wronged(path):
        head, tail = os.path.split(path.rstrip("/"))
        swapped = tail[:-1] + ("q" if tail[-1] != "q" else "r")
        return os.path.join(head, swapped)

    def run(self, binary):
        project = self.project
        project.lay()
        site = project.site
        extra = {
            "e_file.rs": 'pub fn run(x: i32) -> String {\n    format!("{} {} {x}", rusterpret_test_faulty::place(), file!())\n}\n',
            "e_crate_panic.rs": "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::third(&[x])\n}\n",
            "e_crate_text.rs": "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::text() + x\n}\n",
            "e_crate_misuse.rs": "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::third(x, 2)\n}\n",
            "e_crate_private.rs": "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::nothing_there(x)\n}\n",
            "e_local_misuse.rs": "pub fn run(x: i32) -> i32 {\n    mylib::any_u8(x)\n}\n",
            "e_local_panic.rs": "pub fn run(x: i32) -> i32 {\n    mylib::text() + x\n}\n",
            "e_generic.rs": "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::each(&[x], |one| one.missing())\n}\n",
            "e_manifest.rs": 'pub fn run(x: i32) -> String {\n    format!("{:?} {:?} {x}", option_env!("CARGO_MANIFEST_DIR"), option_env!("CARGO_HOME"))\n}\n',
            "e_current.rs": 'pub fn run(x: i32) -> String {\n    format!("{:?} {:?} {:?} {x}", std::env::current_dir(), std::env::var("HOME"), std::env::current_exe())\n}\n',
            "e_ok.rs": "pub fn run(x: i32) -> i32 {\n    mylib::resumed_fresh as usize as i32 * 0 + rusterpret_test_faulty::each(&[x], |one| one + 1)\n}\n",
        }
        for name, text in extra.items():
            (site / name).write_text(text)
        log = project.work / "server.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(self.port), "--api"], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=project.environment(), start_new_session=True)
        answers = {}
        try:
            while "\napi http://" not in log.read_text():
                if server.poll() is not None:
                    raise SystemExit(log.read_text())
                time.sleep(0.05)
            for name in ["index", "local", *[n[:-3] for n in extra]]:
                answers[name] = self.asked(name)
            cache = project.work / "cache"
            copies = [p for p in cache.rglob("*") if p.is_dir() and p.parent.name in ("copies", "copy")]
            copy = copies[0] if copies else cache
            cache_file = next(p for p in cache.rglob("*") if p.is_file())
            copy_file = next((p for p in copy.rglob("*") if p.is_file()), cache_file)
            toolchain = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, cwd=project.root).stdout.strip()
            home = os.path.expanduser("~")
            home_file = next((os.path.join(home, n) for n in (".profile", ".bashrc", ".bash_logout") if os.path.exists(os.path.join(home, n))), home + "/.profile")
            roots = {
                "cargohome": (str(project.home), str(project.home / "config.toml")),
                "cache": (str(cache), str(cache_file)),
                "copy": (str(copy), str(copy_file)),
                "toolchain": (toolchain, toolchain + "/lib/rustlib/src/rust/library/core/src/lib.rs"),
                "home": (home, home_file),
                "site": (str(site), str(site / "index.rs")),
            }
            print("roots:", {k: v[0].replace(str(project.work), "W") for k, v in roots.items()})
            guesses = {}
            for name, (folder, file) in roots.items():
                wrong = self.wronged(folder)
                wrong_file = wrong + file[len(folder):]
                made = self.pages(name, folder, wrong, file, wrong_file)
                for page, text in made.items():
                    (site / f"{page}.rs").write_text(text)
                guesses[name] = (folder, wrong, file, wrong_file, made)
            for name, (folder, wrong, file, wrong_file, made) in guesses.items():
                for page in made:
                    answers[page] = self.asked(page)
            text = log.read_text()
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        real = {"work": str(project.work), "home": os.path.expanduser("~"), "toolchain": toolchain}
        print("\n== real paths in answers of pages that did not write them")
        leaks = 0
        for name, entry in answers.items():
            if name.startswith("g_"):
                continue
            blob = json.dumps(entry)
            found = sorted({m for root in real.values() for m in re.findall(re.escape(root) + r"[^\s\"'\\`:,)]*", blob)})
            leaks += bool(found)
            status = entry["get"][0]
            print(f"{name}: {status} {entry['get'][1][:140]!r}{' LEAKS ' + str([f.replace(str(project.work), 'W') for f in found[:4]]) if found else ''}")
        print("\n== describe of index: the arguments shown")
        shown = json.loads(answers["index"]["describe"][1])
        print(json.dumps(shown)[:1500].replace(str(project.work), "REALWORK"))
        print("\n== right against wrong guess, the whole answer (get, run, describe, mcp) and the log lines")
        differing = 0
        for name, (folder, wrong, file, wrong_file, made) in guesses.items():
            kinds = sorted({page.split("_")[1] for page in made})
            for kind in kinds:
                right_page, wrong_page = f"g_{kind}_{name}_right", f"g_{kind}_{name}_wrong"
                a = json.dumps(answers[right_page]).replace(right_page, "PAGE").replace(file, "FILE").replace(folder, "ROOT")
                b = json.dumps(answers[wrong_page]).replace(wrong_page, "PAGE").replace(wrong_file, "FILE").replace(wrong, "ROOT")
                la = [re.sub(r" in \d+ ms|Steps=\d+", "", l).replace(right_page, "PAGE").replace(file, "FILE").replace(folder, "ROOT") for l in text.splitlines() if right_page in l]
                lb = [re.sub(r" in \d+ ms|Steps=\d+", "", l).replace(wrong_page, "PAGE").replace(wrong_file, "FILE").replace(wrong, "ROOT") for l in text.splitlines() if wrong_page in l]
                same = a == b and la == lb
                differing += not same
                status = answers[right_page]["get"][0]
                note = ""
                if not same:
                    import difflib
                    sm = difflib.SequenceMatcher(None, a, b, autojunk=False)
                    note = " " + str([(a[i1:i2][:90], b[j1:j2][:90]) for t, i1, i2, j1, j2 in sm.get_opcodes() if t != "equal"][:3]).replace(str(project.work), "W")
                    if a == b:
                        note = " only the log differs: " + str((la[:2], lb[:2]))[:300].replace(str(project.work), "W")
                print(f"{name} {kind}: {status} {'same' if same else 'DIFFERENT' + note}")
        print(f"\nleaks: {leaks}; differing pairs: {differing}")
        loglines = [l for l in text.splitlines() if any(root in l for root in real.values()) and "g_" not in l]
        print("log lines with a real path not from a guess page:", len(loglines))
        for l in loglines[:8]:
            print("   ", l[:200].replace(str(project.work), "W"))
        with open(project.work / "answers.json", "w") as kept:
            json.dump(answers, kept, indent=1)


Guess(sys.argv[1], sys.argv[2], int(sys.argv[3])).run(sys.argv[4])
