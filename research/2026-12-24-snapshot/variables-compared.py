import sys, re, os
def load(name):
    out = {}
    for line in open(f"etrace-{name}.txt", errors="replace"):
        if "execve(" not in line or "--crate-name" not in line or "ENOENT" in line or "/bin/rustc\"," in line.split("[")[0]:
            continue
        head, _, rest = line.partition("], [")
        crate = re.search(r'"--crate-name", "([^"]+)"', head)
        if not crate or "bin/rusterpret" not in head.split(",")[0] and "rusterpret" not in head.split(",")[0]:
            continue
        pairs = re.findall(r'"((?:[^"\\]|\\.)*)"', rest)
        env = {}
        for pair in pairs:
            key, _, value = pair.partition("=")
            value = value.replace(f"e-{name}", "e-X").replace(f"eh-{name}", "eh-X")
            value = re.sub(r"0\.1\.3[67]-2-nightly", "V-2-nightly", value)
            value = re.sub(r"calls/\d+-\d+", "calls/RUN", value)
            value = re.sub(r"crates/[0-9a-f]{16}", "crates/HASH", value)
            value = value.replace("wtm37/target/release/rusterpret", "BIN").replace("pub036/inst-line/bin/rusterpret", "BIN")
            env[key] = value
        out.setdefault(crate.group(1), []).append(env)
    return out
old, new = load("old"), load("new")
print("crates old", {k: len(v) for k, v in old.items()}, "new", {k: len(v) for k, v in new.items()})
for crate in sorted(set(old) | set(new)):
    a = old.get(crate, [{}])[-1]; b = new.get(crate, [{}])[-1]
    for key in sorted(set(a) | set(b)):
        if a.get(key) != b.get(key):
            print(crate, key, "\n   old:", str(a.get(key))[:260], "\n   new:", str(b.get(key))[:260])
