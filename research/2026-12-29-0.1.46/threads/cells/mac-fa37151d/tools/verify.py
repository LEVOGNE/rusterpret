import ast
import re
import socket
import sys
from pathlib import Path

root = Path(sys.argv[1])
logs = root / "log"
expected = {
    "threads-rows": "limits::the_rows_of_threads_are_rows_on_linux_only",
    "threads-refused": "threads_give_what_native_rust_gives_where_the_program_fixes_the_result",
    "threads-locals": "closures_as_function_pointers_and_thread_locals_answer_like_native_rust",
    "threads-printing": "a_page_prints_what_the_native_program_prints_until_its_end",
}
bindings = {"preflight": 4, "steps-before": 1, "steps-after": 1}

for label, name in expected.items():
    out = (logs / f"{label}.log").read_text()
    assert (logs / f"{label}.exit").read_text().strip() == "0", label
    assert f"test {name} ... ok" in out, label
    assert "1 passed; 0 failed; 0 ignored" in out, label
    assert not re.search(r"skipp?(?:ed|ing)|\bSKIP\b", out, re.I), label
    bindings[label] = int(label != "threads-rows")
    print(f"{label}: one test passed, exit 0, no skip")

for label, count in bindings.items():
    data = (logs / f"{label}.binds").read_text().splitlines()
    assert len(data) == count, (label, data)
    actual = []
    for line in data:
        match = re.fullmatch(r"(\d+) loopback 127\.0\.0\.1 requested=(\d+) bound=(\d+)", line)
        assert match, line
        pid, request, port = map(int, match.groups())
        assert 28260 <= port <= 28279 and request in (0, port), line
        actual.append((pid, request, port))
    if label.startswith("steps-"):
        assert actual[0][1:] == (28277, 28277), actual
    if label == "preflight":
        assert {request for _, request, _ in actual} == {0, 28278, 28279}, actual
        assert len({pid for pid, _, _ in actual}) == 2, actual
    print(f"{label}: {count} assigned bind(s)")

phases = []
for label in ("steps-before", "steps-after"):
    assert (logs / f"{label}.exit").read_text().strip() == "0", label
    assert not (logs / f"{label}.stderr").read_text(), label
    lines = (logs / f"{label}.txt").read_bytes().splitlines(keepends=True)
    assert len(lines) == 7, label
    assert "rusterpret" in ast.literal_eval(lines[-1].decode()), label
    phases.append(lines[:-1])
assert phases[0] == phases[1]
for i, line in enumerate(phases[0]):
    name, turn, status, steps, body = line.decode().rstrip("\n").split(" ", 4)
    assert name == ("fib.rs", "output.rs", "local.rs")[i // 2]
    assert int(turn) == i % 2 and int(status) == 200 and int(steps) > 0
    assert len(ast.literal_eval(body)) < 200
    print(line.decode().rstrip("\n"))
print("Compared the first six output lines byte for byte, omitting the final server-log line.")

for port in range(28260, 28280):
    with socket.socket() as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        sock.bind(("127.0.0.1", port))
        sock.listen()
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.bind(("127.0.0.1", port))
    print(f"127.0.0.1:{port} TCP bind/listen and UDP bind free")
