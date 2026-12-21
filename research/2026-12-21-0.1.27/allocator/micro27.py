import os
import statistics
import subprocess
import sys
import time


class Micro:
    def __init__(self, work, toolchain, crates, large, tiny, arms):
        self.work, self.toolchain = work, toolchain
        self.cases = (("one line", tiny, []), ("strsim", crates + "/strsim-0.11.1", []), ("base64", large, ["--cfg", 'feature="alloc"']))
        self.arms = [pair.split("=", 1) for pair in arms]

    def timed(self, command, folder, out):
        os.makedirs(out, exist_ok=True)
        began = time.perf_counter()
        ran = subprocess.run(command + [out], env={"PATH": "/usr/bin:/bin"}, cwd=folder, capture_output=True)
        if ran.returncode != 0:
            raise SystemExit(ran.stderr[:400])
        return (time.perf_counter() - began) * 1000

    def run(self):
        print(f"case\tprogram\truns\tmedian ms\tp95 ms\tlowest ms\thighest ms\tload", flush=True)
        for name, folder, extra in self.cases:
            given = ["--crate-name", "probe", "--edition=2018", folder + "/src/lib.rs", "--crate-type", "lib", "--emit=dep-info,metadata", "--cap-lints", "allow"] + extra + ["--out-dir"]
            commands = [("rustc", [self.toolchain + "/bin/rustc"] + given)] + [(tag, [program, "--enclosed", folder, "", "rustc"] + given) for tag, program in self.arms]
            times = {tag: [] for tag, _ in commands}
            for turn in range(42):
                for tag, command in commands if turn % 2 == 0 else commands[::-1]:
                    times[tag].append(self.timed(command, folder, f"{self.work}/out-{turn % 2}"))
            for tag, _ in commands:
                kept = sorted(times[tag][2:])
                load = open("/proc/loadavg").read().split()[0]
                print(f"{name}\t{tag}\t{len(kept)}\t{statistics.median(kept):.1f}\t{kept[int(len(kept) * 0.95) - 1]:.1f}\t{kept[0]:.1f}\t{kept[-1]:.1f}\t{load}", flush=True)


Micro(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6:]).run()
