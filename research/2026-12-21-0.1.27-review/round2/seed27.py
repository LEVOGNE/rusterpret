import json
import os
import random
import signal
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from probe27 import Gate, Server


class Book:
    BODIES = [
        "    let mut kept = vec![x, K, x * 3, -x];\n    kept.sort();\n    kept.dedup();\n    format!(\"{kept:?}\")\n",
        "    let mut map = std::collections::HashMap::new();\n    for i in 0..K {\n        *map.entry(i % 5).or_insert(0) += i + x;\n    }\n    let ordered: std::collections::BTreeMap<_, _> = map.into_iter().collect();\n    format!(\"{ordered:?}\")\n",
        "    let total: i64 = (0..K as i64).map(|i| i * x as i64).filter(|i| i % 3 != 0).sum();\n    total.to_string()\n",
        "    let text = \"ab\".repeat((K % 7) as usize + 1);\n    let back: String = text.chars().rev().collect();\n    format!(\"{back}{}\", x.abs())\n",
        "    let shown: Vec<Box<dyn std::fmt::Display>> = vec![Box::new(x), Box::new(K as f64 / 4.0), Box::new(\"s\")];\n    shown.iter().map(|one| one.to_string()).collect::<Vec<_>>().join(\"|\")\n",
        "    fn half(text: &str) -> Result<i32, std::num::ParseIntError> {\n        Ok(text.parse::<i32>()? / 2)\n    }\n    format!(\"{:?} {:?}\", half(&(x + K).to_string()), half(\"k\").is_err())\n",
        "    let mut queue = std::collections::VecDeque::new();\n    let mut set = std::collections::BTreeSet::new();\n    for i in 0..K {\n        queue.push_front(i ^ x);\n        set.insert((i * x) % 7);\n    }\n    format!(\"{:?} {:?}\", queue.iter().take(4).collect::<Vec<_>>(), set)\n",
        "    format!(\"{:>8}|{:#x}|{:08.3}|{:?}\", x, K, x as f64 / 7.0, Some(K).zip(x.checked_div(K - 9)))\n",
        "    let words = [\"pear\", \"fig\", \"apple\"];\n    let mut sorted = words.to_vec();\n    sorted.sort_by_key(|word| std::cmp::Reverse(word.len() as i32 * x.signum()));\n    format!(\"{} {}\", sorted.concat(), K.pow(2).leading_zeros())\n",
        "    let cell = std::rc::Rc::new(std::cell::RefCell::new(vec![K]));\n    let other = std::rc::Rc::clone(&cell);\n    other.borrow_mut().push(x);\n    format!(\"{:?} {}\", cell.borrow(), std::rc::Rc::strong_count(&cell))\n",
    ]

    @classmethod
    def page(cls, body, constant, broken=False):
        text = cls.BODIES[body].replace("K", str(constant))
        wrong = "    let wrong: &str = x;\n" if broken else ""
        return f"pub fn run(x: i32) -> String {{\n{wrong}{text}}}\n"


class Branches:
    def __init__(self, work, port, pages, rounds):
        self.work, self.port, self.pages, self.rounds = Path(work), port, pages, rounds

    def script(self):
        chooser = random.Random(2727)
        state = {f"p{i}": (i % len(Book.BODIES), 10 + i) for i in range(self.pages)}
        steps = [("put", name, Book.page(*value)) for name, value in state.items()]
        for round_ in range(self.rounds):
            for name in state:
                steps.append(("get", name, chooser.randint(-30, 30)))
            for _ in range(max(2, self.pages // 4)):
                name = chooser.choice(list(state))
                kind = chooser.random()
                if kind < 0.25:
                    steps.append(("put", name, Book.page(*state[name], broken=True)))
                    steps.append(("get", name, 1))
                    if chooser.random() < 0.5:
                        steps.append(("put", name, Book.page(state[name][0], 77, broken=True)))
                        steps.append(("get", name, 2))
                state[name] = (chooser.randrange(len(Book.BODIES)), chooser.randint(10, 60))
                steps.append(("put", name, Book.page(*state[name])))
                steps.append(("get", name, chooser.randint(-30, 30)))
            steps.append(("storm", round_, [(name, chooser.randint(-30, 30)) for name in state for _ in range(2)]))
        return steps

    def play(self, tag, binary, options, environment):
        server = None
        answers = []
        steps = self.script()
        files = {f"{name}.rs": text for kind, name, text in steps[: self.pages] if kind == "put"}
        server = Server(self.work / tag, binary, self.port, files, options, environment)
        try:
            for kind, name, given in steps[self.pages:]:
                if kind == "put":
                    server.put(f"{name}.rs", given)
                elif kind == "get":
                    reply = server.get(f"/{name}?x={given}")
                    answers.append((name, given, reply["status"], reply["body"]))
                else:
                    found = {}
                    def ask(pair, slot):
                        reply = server.get(f"/{pair[0]}?x={pair[1]}")
                        found[slot] = (pair[0], pair[1], reply["status"], reply["body"])
                    threads = [threading.Thread(target=ask, args=(pair, slot)) for slot, pair in enumerate(given)]
                    for thread in threads:
                        thread.start()
                    for thread in threads:
                        thread.join()
                    answers.extend(found[slot] for slot in range(len(given)))
            return answers, server.text()
        finally:
            server.stop()

    def run(self, old, new, arms):
        base, base_log = self.play("old", old, [], {})
        print(f"0.1.26: {len(base)} answers, {sum(1 for a in base if a[2] == 200)} with 200, {sum(1 for a in base if a[2] == 500)} with 500")
        good = True
        for tag, options, environment in arms:
            found, log = self.play(tag, new, options, environment)
            differing = [(a, b) for a, b in zip(base, found) if a != b]
            sent = [int(line.rsplit(", ", 1)[1].split(" ")[0]) for line in log.splitlines() if line.startswith("prepared ") and " sent)" in line]
            print(f"{tag}: {len(found)} answers, differing {len(differing)}, 'did not fit' {log.count('did not fit')}, internal {log.count('internal interpreter error')}, 503 {sum(1 for a in found if a[2] == 503)}, preparations that sent {len(sent)}: over 900 functions {sum(1 for n in sent if n > 900)}, none {sum(1 for n in sent if n == 0)}, between {sum(1 for n in sent if 0 < n <= 900)}")
            for a, b in differing[:5]:
                print("   0.1.26", json.dumps(a)[:300])
                print("   new   ", json.dumps(b)[:300])
            good &= not differing and "did not fit" not in log
        return good


class Evicted:
    def __init__(self, work, port, gate_port, binary):
        self.work, self.port, self.gate_port, self.binary = Path(work), port, gate_port, binary

    def run(self):
        hold = {"on": True}

        def policy(text):
            return None if text == "analysis h.rs" and hold["on"] else "go"

        gate = Gate(self.gate_port, policy)
        plain = lambda factor: f"pub fn run(x: i32) -> String {{\n    format!(\"{{:?}}\", vec![x * {factor}; 2])\n}}\n"
        wrong = "pub fn run(x: i32) -> i32 {\n    let text: &str = x;\n    x\n}\n"
        files = {"a.rs": plain(2), "h.rs": plain(3), "b.rs": plain(4), "c.rs": plain(5), "d.rs": plain(6), "e.rs": plain(7), "bad1.rs": wrong, "bad2.rs": wrong, "bad3.rs": wrong}
        server = Server(self.work / "evicted", self.binary, self.port, files, [], {"RUSTERPRET_GATE": gate.address})
        try:
            print("  /a", server.get("/a?x=1")["body"])
            first = set(server.workers())
            box = {}
            holder = threading.Thread(target=lambda: box.update(reply=server.get("/h?x=1")))
            holder.start()
            _, connection = gate.wait_held("analysis h.rs")
            hold["on"] = False
            for page, bad in (("b", "bad1"), ("c", "bad2"), ("d", "bad3")):
                reply = server.get(f"/{page}?x=1")
                bad_reply = server.get(f"/{bad}?x=1")
                others = [pid for pid in server.workers() if pid not in first]
                print(f"  /{page} {reply['status']} {reply['body']} /{bad} {bad_reply['status']}; workers besides the first {others}")
                for pid in others:
                    os.kill(pid, signal.SIGKILL)
                time.sleep(0.3)
            print("  /e", server.get("/e?x=1")["body"], "workers", server.workers())
            connection.sendall(b"go\n")
            holder.join(60)
            print("  /h", box["reply"]["status"], box["reply"]["body"])
            results = []
            for round_ in range(3):
                server.put("a.rs", plain(20 + round_))
                reply = server.get("/a?x=1")
                results.append((reply["status"], reply["body"]))
                reply = server.get("/h?x=2")
                results.append((reply["status"], reply["body"]))
            print("  after the seed of the first worker was pushed out:", results)
            log = server.text()
            print("  log:", *[line for line in log.splitlines() if line.startswith("rusterpret:")], sep="\n    ")
            print("  prepared:", *[line for line in log.splitlines() if line.startswith("prepared a.rs") or line.startswith("prepared h.rs")], sep="\n    ")
        finally:
            server.stop()
            gate.close()


class Hooked:
    def __init__(self, work, port, gate_port, binary, word, hold, limit):
        self.work, self.port, self.gate_port, self.binary, self.word, self.hold, self.limit = Path(work), port, gate_port, binary, word, hold, limit

    def run(self):
        count = {"answered": 0}

        def policy(text):
            if text.startswith("seed"):
                return self.word
            if text.startswith("answered"):
                count["answered"] += 1
                if count["answered"] == 2:
                    return None if self.hold == "hang" else self.hold
            return "go"

        gate = Gate(self.gate_port, policy)
        page = lambda factor: f"pub fn run(x: i32) -> String {{\n    format!(\"{{:?}}\", vec![x * {factor}; 2])\n}}\n"
        files = {"a.rs": "pub fn run(x: i32) -> i32 {\n    let unused = 1;\n    x\n}\n", "b.rs": page(3), "c.rs": page(4)}
        server = Server(self.work / f"hooked-{self.word}-{self.hold}", self.binary, self.port, files, ["--analysis-limit", str(self.limit)], {"RUSTERPRET_GATE": gate.address, "RUSTERPRET_GATE_SEEDS": "1", "RUSTERPRET_GATE_ANSWERS": "1"})
        try:
            for name in ("a", "b", "c", "b"):
                reply = server.get(f"/{name}?x=5")
                print(f"  {self.word}/{self.hold}: /{name} -> {reply['status']} in {reply['seconds']} s: {reply['body'][:160]!r}")
            log = server.text()
            print("  log:", *[line[:230] for line in log.splitlines() if line.startswith(("rusterpret:", "GET", "warning: unused"))], sep="\n    ")
        finally:
            server.stop()
            gate.close()


if __name__ == "__main__":
    kind, work = sys.argv[1], sys.argv[2]
    if kind == "branches":
        port, old, new, pages, rounds = int(sys.argv[3]), sys.argv[4], sys.argv[5], int(sys.argv[6]), int(sys.argv[7])
        arms = [("new", [], {}), ("new-api", ["--api"], {}), ("stock-0", [], {"RUSTERPRET_GATE_STOCK": "0"})]
        arms += [(f"stock-{limit}", [], {"RUSTERPRET_GATE_STOCK": str(limit)}) for limit in sys.argv[8:]]
        sys.exit(0 if Branches(work, port, pages, rounds).run(old, new, arms) else 1)
    if kind == "evicted":
        Evicted(work, int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]).run()
    if kind == "hooked":
        Hooked(work, int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], sys.argv[6], sys.argv[7], int(sys.argv[8])).run()
