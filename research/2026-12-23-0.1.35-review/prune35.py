import fcntl
import os
import subprocess
import sys
import threading
import time
from pathlib import Path


class Prune:
    def __init__(self, work, binary):
        self.work, self.binary = Path(work).resolve(), binary
        self.count = 0

    def fresh(self):
        self.count += 1
        base = self.work / f"case{self.count}"
        (base / "cache").mkdir(parents=True)
        (base / "outside").mkdir()
        (base / "outside/keep.txt").write_text("must stay")
        return base

    @staticmethod
    def shelf(cache, name, marker="ready", files=1):
        folder = cache / name
        (folder / "library/lib").mkdir(parents=True)
        for n in range(files):
            (folder / f"library/lib/f{n}").write_bytes(b"x" * 1000)
        if marker:
            (folder / marker).write_text("")
        return folder

    def call(self, cache, *args, timeout=20, env=None):
        environment = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
        environment["RUSTERPRET_CACHE"] = str(cache)
        environment.update(env or {})
        try:
            done = subprocess.run([self.binary, "cache", *args], env=environment, capture_output=True, text=True, timeout=timeout)
            return done.returncode, (done.stdout + done.stderr).strip()
        except subprocess.TimeoutExpired as expired:
            return "HANG", f"no end within {timeout} s"

    def report(self, label, base, result, checks):
        shown = str(result[1]).replace(str(base), "B").replace("\n", " | ")[:420]
        verdicts = []
        for what, ok in checks:
            verdicts.append(f"{what}: {'ok' if ok else 'WRONG'}")
        print(f"{label}: exit {result[0]}; {shown}\n    {'; '.join(verdicts)}")
        return all(ok for _, ok in checks)

    def run(self):
        good = True
        b = self.fresh(); c = b / "cache"
        names = ["0.1.36-2-a", "0.1.36-2-", "0.1.36-x-a", "0.1.36-2", "0.1.36.1-2-a", "1.2-2-a", "0.1.36-2-a b", "0.01.35-2-a", "0.1.35-2-own", "0.1.34-2-old", "v0.1.36-2-a", "0.1.36--2-a", "00.001.036-2-a", "0.1.36-2-a\n"]
        for name in names:
            self.shelf(c, name)
        result = self.call(c, "prune")
        left = sorted(p.name for p in c.iterdir())
        good &= self.report("names", b, result, [
            ("0.1.36-2-a removed", "0.1.36-2-a" not in left),
            ("00.001.036-2-a removed (it is 0.1.36)", "00.001.036-2-a" not in left),
            ("0.1.36-2-a b removed", "0.1.36-2-a b" not in left),
            ("empty rest kept", "0.1.36-2-" in left), ("recipe not digits kept", "0.1.36-x-a" in left),
            ("no rest kept", "0.1.36-2" in left), ("four numbers kept", "0.1.36.1-2-a" in left),
            ("two numbers kept", "1.2-2-a" in left), ("own kept", "0.1.35-2-own" in left),
            ("0.01.35 counts as own and stays", "0.01.35-2-a" in left), ("0.1.34 kept without --all", "0.1.34-2-old" in left),
            ("v prefix kept", "v0.1.36-2-a" in left), ("double dash kept", "0.1.36--2-a" in left),
        ])
        print("    left:", left)

        b = self.fresh(); c = b / "cache"
        self.shelf(c, "0.1.36-2-nomark", marker=None)
        self.shelf(c, "0.1.36-2-lockonly", marker="lock")
        (b / "outside/real").mkdir()
        (b / "outside/real/ready").write_text("")
        (b / "outside/real/keep.txt").write_text("must stay")
        (c / "0.1.36-2-link").symlink_to(b / "outside/real")
        linked = self.shelf(c, "0.1.36-2-innerlink")
        (linked / "library/out").symlink_to(b / "outside")
        whole = self.shelf(c, "0.1.36-2-librarylink")
        import shutil
        shutil.rmtree(whole / "library")
        (whole / "library").symlink_to(b / "outside")
        marker = self.shelf(c, "0.1.36-2-markerlink", marker=None)
        (marker / "ready").symlink_to(b / "outside/keep.txt")
        result = self.call(c, "prune")
        left = sorted(p.name for p in c.iterdir())
        good &= self.report("links", b, result, [
            ("no marker kept", "0.1.36-2-nomark" in left), ("lock alone is a marker: removed", "0.1.36-2-lockonly" not in left),
            ("entry that is a link kept", "0.1.36-2-link" in left), ("its target untouched", (b / "outside/real/keep.txt").exists()),
            ("a link inside: shelf removed", "0.1.36-2-innerlink" not in left), ("library as a link: removed", "0.1.36-2-librarylink" not in left),
            ("ready as a link to a file is no marker: kept", "0.1.36-2-markerlink" in left),
            ("outside untouched", (b / "outside/keep.txt").read_text() == "must stay"),
        ])

        b = self.fresh(); c = b / "cache"
        real = b / "realcache"
        real.mkdir()
        self.shelf(real, "0.1.36-2-a")
        linkcache = b / "linkcache"
        linkcache.symlink_to(real)
        result = self.call(linkcache, "prune")
        good &= self.report("the cache folder itself a link", b, result, [("removed in the real folder", not (real / "0.1.36-2-a").exists()), ("link stays", linkcache.is_symlink())])

        for name in ("lock", "in-use"):
            b = self.fresh(); c = b / "cache"
            folder = self.shelf(c, "0.1.36-2-fifo")
            if name == "in-use":
                os.mkfifo(folder / "in-use")
            else:
                (folder / "ready").unlink()
                (folder / "ready").write_text("")
                os.mkfifo(b / "fifo")
                (folder / "lock").symlink_to(b / "fifo")
            for args in (["prune"], [], ["prune", "--dry-run"]):
                result = self.call(c, *args, timeout=10)
                good &= self.report(f"{name} is a named pipe ({'link to a pipe' if name == 'lock' else 'pipe'}), cache {' '.join(args)}", b, result, [("ends", result[0] != "HANG")])

        b = self.fresh(); c = b / "cache"
        folder = self.shelf(c, "0.1.36-2-held")
        handle = open(folder / "in-use", "w")
        fcntl.flock(handle, fcntl.LOCK_SH)
        result = self.call(c, "prune", "--all")
        good &= self.report("in-use held shared (a running server)", b, result, [("kept", folder.exists())])
        handle.close()
        folder2 = self.shelf(c, "0.1.36-2-preparing")
        lock = open(folder2 / "lock", "w")
        fcntl.flock(lock, fcntl.LOCK_EX)
        result = self.call(c, "prune")
        good &= self.report("lock held (a start that prepares)", b, result, [("kept", folder2.exists()), ("the other one, now free, removed", not folder.exists())])
        lock.close()

        b = self.fresh(); c = b / "cache"
        folders = [self.shelf(c, f"0.1.36-2-many{n}", files=300) for n in range(30)]
        results = []
        threads = [threading.Thread(target=lambda: results.append(self.call(c, "prune", timeout=120))) for _ in range(4)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        exits = sorted(str(r[0]) for r in results)
        removed = sum(r[1].count("removed 0.1.36") for r in results)
        gone = sum(r[1].count("gone ") for r in results)
        kept = sum(r[1].count("kept ") for r in results)
        failed = sum(r[1].count("not removed") for r in results)
        good &= self.report("four prunes at once over 30 shelves", b, (exits, f"removed {removed}, gone {gone}, kept {kept}, not removed {failed}"), [("all removed once", not any(f.exists() for f in folders) and removed == 30), ("no failure", failed == 0 and all(r[0] == 0 for r in results))])

        b = self.fresh(); c = b / "cache"
        self.shelf(c, "0.1.34-2-old")
        result = self.call(c, "prune", "--all", "--dry-run")
        good &= self.report("--all --dry-run", b, result, [("nothing removed", (c / "0.1.34-2-old").exists())])
        result = self.call(c, "prune", "--dry-run", "--all")
        good &= self.report("--dry-run --all", b, result, [("nothing removed", (c / "0.1.34-2-old").exists())])
        for args in (["prune", "--all", "--all"], ["prune", "--force"], ["prune", "--all=1"], ["purge"], ["prune", "x"], ["prune", "--dry-run", "--dry-run", "--all"]):
            result = self.call(c, *args)
            good &= self.report(f"cache {' '.join(args)}", b, result, [("exit 2", result[0] == 2), ("nothing removed", (c / "0.1.34-2-old").exists())])
        result = self.call(c, "prune", "--all")
        good &= self.report("--all", b, result, [("0.1.34 removed", not (c / "0.1.34-2-old").exists())])

        b = self.fresh()
        home = b / "home"
        project = home / "work"
        self.shelf(project, "1.0.0-1-backup", marker="lock")
        result = self.call(project, "prune")
        good &= self.report("RUSTERPRET_CACHE set to a folder of the user holding 1.0.0-1-backup with a file named lock", b, result, [("the user's folder removed: noted, not judged", True)])
        print(f"    it is {'gone' if not (project / '1.0.0-1-backup').exists() else 'still there'}")
        print("\nall as expected:", good)


if __name__ == "__main__":
    Prune(sys.argv[1], sys.argv[2]).run()
