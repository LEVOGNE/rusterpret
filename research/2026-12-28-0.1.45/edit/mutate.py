import subprocess, sys, time, os
from pathlib import Path
root = Path(sys.argv[1]); out = Path(sys.argv[2])
src = root / "src/main.rs"
original = src.read_text()
W6 = ["what_a_page_stopped_inside_a_write_had_written_is_logged_once_and_nothing_else", "a_buffer_of_standard_output_a_page_altered_by_hand_is_not_logged"]
RESET = ["a_change_of_one_function_of_a_local_library_alone_gives_the_new_result_at_the_next_request", "a_local_library_that_another_local_library_uses_runs_like_native_rust_and_a_change_of_it_alone_gives_the_new_result"]
M = [
 ("none", [], W6),
 ("no-rescue", [("        let Some(buffered) = &program.buffered else {", "        let Some(buffered) = None::<&Buffered> else {")], W6),
 ("rescue-only-when-borrowed", [("        if borrowed && flushing {\n            return Err(Self::FLUSHING);\n        }\n", "        if borrowed && flushing {\n            return Err(Self::FLUSHING);\n        }\n        if !borrowed {\n            return Ok(false);\n        }\n")], W6),
 ("buffer-without-length-check", [("        let within = length <= capacity\n            && capacity > 0\n", "        let within = capacity > 0\n")], W6),
 ("no-flush-frame-check", [("        if borrowed && flushing {", "        if borrowed && flushing && false {")], W6),
 ("no-freed-check", [("            && self.heap.free.iter().enumerate().all(|(class, blocks)| {\n                blocks.iter().all(|block| {\n                    let first = Self::BASE + *block as u64;\n                    let last = first.saturating_add(1u64 << class);\n                    pointer.saturating_add(capacity) <= first || pointer >= last\n                })\n            })", "            && (true || self.heap.free.iter().enumerate().all(|(class, blocks)| {\n                blocks.iter().all(|block| {\n                    let first = Self::BASE + *block as u64;\n                    let last = first.saturating_add(1u64 << class);\n                    pointer.saturating_add(capacity) <= first || pointer >= last\n                })\n            }))")], W6),
 ("state-never-complete", [("        if value(buffered.state) != Some(buffered.complete) {", "        if value(buffered.state) != Some(buffered.complete.wrapping_add(1)) {")], W6),
 ("no-state-check", [("        if value(buffered.state) != Some(buffered.complete) {\n            return Ok(false);\n        }\n", "")], W6),
 ("stock-kept-after-a-changed-hash", [("        if changed || stock.image.len() > Gate::stock() {", "        if stock.image.len() > Gate::stock() {")], RESET),
 ("buffered-kept-after-a-changed-hash", [("            *stock = Stock {\n                veil: std::mem::take(&mut stock.veil),\n                ..Stock::default()\n            };", "            *stock = Stock {\n                veil: std::mem::take(&mut stock.veil),\n                buffered: stock.buffered.take(),\n                ..Stock::default()\n            };")], RESET + W6),
]
lines = []
try:
    for name, changes, tests in M:
        text = original
        for a, b in changes:
            if text.count(a) != 1:
                raise SystemExit(f"{name}: pattern found {text.count(a)} times")
            text = text.replace(a, b)
        src.write_text(text)
        build = subprocess.run(["cargo", "build"], cwd=root, capture_output=True, text=True)
        if build.returncode:
            lines.append(f"{name}: build failed\n{build.stderr[-2000:]}"); continue
        for test in tests:
            began = time.monotonic()
            run = subprocess.run(["cargo", "test", "--test", "acceptance", "--", "--exact", test], cwd=root, capture_output=True, text=True)
            took = time.monotonic() - began
            panic = [l for l in (run.stdout + run.stderr).splitlines() if "panicked at" in l or l.startswith("test result")]
            verdict = "green" if run.returncode == 0 else "red"
            lines.append(f"{name} against {test}: {verdict} ({took:.2f} s) {' | '.join(panic)[:600]}")
            print(lines[-1], flush=True)
finally:
    src.write_text(original)
    (out).write_text("\n".join(lines) + "\n")
