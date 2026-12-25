import os, subprocess, sys
ROOT = os.getcwd()
M = {
 "by-name": [("                Some((_, taken)) => return taken,\n", "                Some(_) => {}\n")],
 "identity-as-a-program": [("                            tcx.crate_name(*krate),\n                            false,", "                            tcx.crate_name(*krate),\n                            true,")],
 "marks-with-a-target": [('        let mut asked = vec![\n            Self::DRY,\n            "--frozen",\n            "--lib",', '        let target = Library::target();\n        let mut asked = vec![\n            Self::DRY,\n            "--frozen",\n            "--lib",\n            "--target",\n            &target,')],
 "marks-of-the-check": [("        let native = Self::noted(&calls.join(Shim::MARKED));", "        let native = Self::noted(&calls.join(Shim::NOTED));")],
 "wrapper-runs-on": [("            if self.marks.is_some() {\n                return ExitCode::SUCCESS;\n            }", "            if false {\n                return ExitCode::SUCCESS;\n            }")],
 "first-mark-only": [('                .filter_map(|value| value.strip_prefix("metadata=").map(str::to_owned))\n                .collect();', '                .filter_map(|value| value.strip_prefix("metadata=").map(str::to_owned))\n                .take(1)\n                .collect();')],
}
TESTS = ["an_instance_two_libraries", "the_marks_read", "the_wrapper_asked_for_the_marks"]
src = open(ROOT + "/src/main.rs").read()
for name in sys.argv[1:] or M:
    text = src
    for old, new in M[name]:
        assert text.count(old) == 1, (name, text.count(old))
        text = text.replace(old, new)
    open(ROOT + "/src/main.rs", "w").write(text)
    ran = subprocess.run(["cargo", "test", "-q", "--test", "acceptance", "--", *TESTS], cwd=ROOT, capture_output=True, text=True)
    out = ran.stdout + ran.stderr
    failed = sorted({line.split()[1] for line in out.splitlines() if line.startswith("test ") and line.endswith("FAILED")} | {line.strip() for line in out.splitlines() if line.startswith("    ") and "::" not in line and line.strip().replace("_", "").isalnum() and "_" in line})
    result = [line for line in out.splitlines() if line.startswith("test result")][-1:] or [out[-300:]]
    print(name, "|", result[0][:60], "|", ", ".join(failed)[:400], flush=True)
open(ROOT + "/src/main.rs", "w").write(src)
