import json
import os
import shutil
import statistics
import sys
import threading
import time
from pathlib import Path

sys.path.insert(0, sys.argv[1])
from measure import Server


class Setting:
    def __init__(self, name, arenas):
        self.name, self.arenas = name, arenas

    def environment(self):
        environment = dict(os.environ)
        environment.pop("MALLOC_ARENA_MAX", None)
        if self.arenas is not None:
            environment["MALLOC_ARENA_MAX"] = self.arenas
        return environment


class Arenas:
    PORT = 29732
    MARKS = Path("/srv/az5-runner/projekte/.messmarken")
    SETTINGS = [Setting("set-by-rusterpret-A", None), Setting("empty-from-the-operator", ""), Setting("set-by-rusterpret-B", None)]
    EDITS = 30
    CRATE_EDITS = 10
    CONCURRENT = 125

    def __init__(self, root, binary, out, rounds):
        self.root, self.binary, self.out, self.rounds = Path(root), binary, Path(out), rounds
        self.out.mkdir(parents=True, exist_ok=True)
        self.small = (self.root / "tests/programs/abstractions.rs").read_text()
        programs = sorted(self.root.glob("tests/programs/*.rs"), key=lambda path: len(path.read_text().splitlines()))
        self.largest = programs[-1]
        self.values = {setting.name: {measure: [] for measure in self.MEASURES} for setting in self.SETTINGS}

    MEASURES = ("edit", "first", "crate", "four", "eight")

    def site(self, name, files):
        folder = self.out / "sites" / name
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        for file, text in files.items():
            (folder / file).write_text(text)
        return folder

    def cache(self, setting):
        return self.out / f"cache-{setting.name}"

    def timed(self, call):
        began = time.perf_counter()
        call()
        return (time.perf_counter() - began) * 1000.0

    def edit(self, setting):
        folder = self.site(f"edit-{setting.name}", {"p0.rs": self.small, self.largest.name: self.largest.read_text()})
        with Server(self.binary, folder, self.PORT, self.cache(setting), setting.environment()) as server:
            first = self.timed(lambda: server.fresh(f"/{self.largest.stem}?x=7"))
            server.fresh("/p0?x=7")
            taken = []
            for mark in range(self.EDITS):
                (folder / "p0.rs").write_text(f"{self.small}\n// {mark}\n")
                taken.append(self.timed(lambda: server.fresh("/p0?x=7")))
        return first, statistics.median(taken)

    def crate(self, setting):
        project = self.out / "sites" / f"crate-{setting.name}"
        shutil.rmtree(project, ignore_errors=True)
        shutil.copytree(self.root / "research/2026-12-04-first-crate/project", project)
        index = (project / "index.rs").read_text()
        with Server(self.binary, project, self.PORT, self.cache(setting), setting.environment()) as server:
            server.get("/").read()
            taken = []
            for mark in range(self.CRATE_EDITS):
                (project / "index.rs").write_text(f"{index}\n// {mark}\n")
                taken.append(self.timed(lambda: server.fresh("/")))
        return statistics.median(taken)

    def concurrent(self, setting, clients):
        folder = self.site(f"many-{setting.name}-{clients}", {f"p{page}.rs": self.small for page in range(clients)})
        with Server(self.binary, folder, self.PORT, self.cache(setting), setting.environment()) as server:
            for page in range(clients):
                server.fresh(f"/p{page}?x=7")

            def client(page):
                for mark in range(self.CONCURRENT):
                    (folder / f"p{page}.rs").write_text(f"{self.small}\n// {mark}\n")
                    server.fresh(f"/p{page}?x=7")

            threads = [threading.Thread(target=client, args=(page,)) for page in range(clients)]
            began = time.perf_counter()
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join()
            return clients * self.CONCURRENT / (time.perf_counter() - began)

    def one(self, setting):
        first, edit = self.edit(setting)
        values = self.values[setting.name]
        values["first"].append(first)
        values["edit"].append(edit)
        values["crate"].append(self.crate(setting))
        values["four"].append(self.concurrent(setting, 4))
        values["eight"].append(self.concurrent(setting, 8))

    def run(self, direction):
        order = self.SETTINGS if direction == "forward" else list(reversed(self.SETTINGS))
        for setting in order:
            self.one(setting)
        for setting in self.SETTINGS:
            self.values[setting.name] = {measure: [] for measure in self.MEASURES}
        for round in range(self.rounds):
            for setting in order:
                self.one(setting)
            with (self.out / f"progress-{direction}.txt").open("a") as progress:
                progress.write(f"{time.strftime('%H:%M:%S')} round {round + 1} load {os.getloadavg()[0]:.2f} {Path('/proc/pressure/io').read_text().splitlines()[0]}\n")
        result = {name: {measure: statistics.median(values) for measure, values in measures.items()} for name, measures in self.values.items()}
        raw = {name: measures for name, measures in self.values.items()}
        (self.out / f"result-{direction}.json").write_text(json.dumps({"medians": result, "rounds": raw, "largest": self.largest.name}, indent=1))
        return result

    def all(self):
        self.MARKS.mkdir(parents=True, exist_ok=True)
        mark = self.MARKS / f"rusterpret-{os.getpid()}.json"
        mark.write_text(json.dumps({"pid": os.getpid(), "start": time.strftime("%Y-%m-%dT%H:%M:%S%z"), "ende": time.strftime("%Y-%m-%dT%H:%M:%S%z", time.localtime(time.time() + 7200)), "was": "rounds of MALLOC_ARENA_MAX, candidate 0.1.47"}))
        try:
            for direction in ("forward", "reversed"):
                result = self.run(direction)
                print(direction, json.dumps(result), flush=True)
        finally:
            mark.unlink(missing_ok=True)


Arenas(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])).all()
