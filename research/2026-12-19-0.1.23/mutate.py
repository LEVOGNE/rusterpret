import subprocess
import sys
from pathlib import Path


class Mutations:
    SOURCE = Path("src/main.rs")
    TESTS = Path("tests/acceptance.rs")
    CONTROL = (
        ("the kind that was met is not asked of the processes that were noted", "        if Self::read() && kin.commands.is_empty() {\n            return;\n        }\n        kin.met(kinds);", "        if Self::read() && kin.commands.is_empty() {\n            return;\n        }", "the_processes_a_server_leaves"),
        ("the kind of process that was met is not asked for", "        for kind in kinds {\n            assert!(\n                self.commands", "        for kind in kinds.iter().take(0) {\n            assert!(\n                self.commands", "the_control_of_the_processes"),
        ("a line of ps that cannot be read is no process", "            .map(|line| {\n                Self::row(line).unwrap_or_else(|| {\n                    panic!(\"a line of ps that cannot be read counts as a process that was not seen: {line:?}\")\n                })\n            })", "            .filter_map(Self::row)", "the_control_of_the_processes"),
        ("the groups a process below the server led are not looked at", "                        || self.groups.contains(group)\n", "", "the_control_of_the_processes"),
        ("a process that was noted is not looked for afterwards", "                            .any(|(known, since)| known == process && since == started))", "                            .any(|(known, since)| known == process && since != started))", "the_control_of_the_processes"),
    )
    CASES = (
        ("a panic that was caught stays the one blamed", "                self.panics.pop();\n                let payload = self\n", "                let payload = self\n", "an_error_of_a_page"),
        ("pow is no overflow", '("num::imp::overflow_panic::pow", "overflow")', '("num::imp::overflow_panic::pow", "panic")', "an_error_of_a_page"),
        ("a resumed panic gets a place", "                        located: !resumed,", "                        located: true,", "an_error_of_a_page"),
        ("the place is given also where it is not known natively", "        placed.filter(|_| self.stood.located)", "        placed", "an_error_of_a_page"),
        ("the payload is read for every panic", "(said, stood, silent && located)", "(said, stood, true)", "an_error_of_a_page"),
        ("a file outside keeps its path in the member", "            false => self.placed(file),", "            false => file.to_owned(),", "an_error_of_a_page"),
        ("no call is noted in a frame", "                    self.frames[current].at = pc as u32;\n", "", "an_error_of_a_page"),
        ("behind the interface the body keeps the path", "            true => Control { server: self }.hidden(&text),", "            true => text,", "an_error_in_a_local_library"),
        ("behind the interface what a page printed keeps the path", "            true => Control { server: self }.veiled(&printed),", "            true => printed,", "an_error_in_a_local_library"),
        ("only the given spelling of a place is replaced", "        if let Ok(real) = fs::canonicalize(path) {\n            found.push(real.as_os_str().as_encoded_bytes().to_vec());\n        }\n", "", "an_error_in_a_local_library"),
        ("the place of a limit is the innermost call, also one of the library", "            let step = self.stood.trace.steps.iter().find(|step| step.line > 0)?;", "            let step = self.stood.trace.steps.first()?;", "the_limits_and_the_borders"),
        ("what a page printed differs from the native program by one line", "        stream == 2\n            && Self::NOTES.contains(&bytes)", "        stream == 3\n            && Self::NOTES.contains(&bytes)", "pages_of_the_review"),
        ("the chain keeps the innermost 32 only", "    const INNER: usize = 24;\n    const OUTER: usize = 8;", "    const INNER: usize = 32;\n    const OUTER: usize = 0;", "the_limits_and_the_borders"),
        ("a message is not cut", "Json::text(Notices::cut(shown(&self.message)))", "Json::text(shown(&self.message))", "the_limits_and_the_borders"),
        ("a name is not cut", "            true => format!(\"{} ...\", &name[..name.floor_char_boundary(Self::NAME)]),", "            true => name.to_owned(),", "the_limits_and_the_borders"),
        ("the depth limit names no place", "            self.stopped = self.frames.last().map(|caller| caller.at);\n            return Err(Fault::Depth(self.limits.depth));", "            return Err(Fault::Depth(self.limits.depth));", "the_limits_and_the_borders"),
        ("the log carries no error", "            kept.tag(tag.render());", "            drop(tag);", "the_log_carries"),
        ("the errors of the log take any room", "            && (*number < oldest || self.tagged > Journal::ROOM)", "            && *number < oldest", "the_log_carries"),
        ("a function of the page is taken for one of the library", "        let library = !function.local && function.origin.is_none();\n        let name = function.name.as_str();", "        let library = true;\n        let name = function.name.as_str();", "the_limits_and_the_borders"),
        ("a refusal gets no member", "                .mistaken(Mistake::rejected(*trouble, report, &prepared.notices)),", "                ,", "the_limits_and_the_borders"),
    )

    @classmethod
    def mutated(cls, file, cases, only):
        original = file.read_text()
        try:
            for name, old, new, test in cases:
                if only and only not in name:
                    continue
                if original.count(old) < 1:
                    print(f"NOT APPLIED\t{name}", flush=True)
                    continue
                file.write_text(original.replace(old, new))
                ran = subprocess.run(["cargo", "test", "--test", "acceptance", "--", test], capture_output=True, text=True)
                built = "error: could not compile" not in ran.stderr
                verdict = "does not build" if not built else ("red" if ran.returncode != 0 else "GREEN")
                print(f"{verdict}\t{file}\t{name}\t{test}", flush=True)
        finally:
            file.write_text(original)

    @classmethod
    def main(cls):
        only = sys.argv[1] if len(sys.argv) > 1 else ""
        cls.mutated(cls.SOURCE, cls.CASES, only)
        cls.mutated(cls.TESTS, cls.CONTROL, only)


Mutations.main()
