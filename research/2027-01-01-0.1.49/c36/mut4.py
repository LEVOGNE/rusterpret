import subprocess, sys, datetime


class Mutations:
    RUN = "a_link_laid_where_the_folder_of_a_run_belongs_is_refused_and_a_folder_left_there_is_replaced"
    NAMES = "the_removal_of_the_runs_of_an_ended_server_takes_only_the_names_the_program_makes"
    LINKS = "a_link_in_the_folder_of_a_project_in_the_cache_is_refused_before_anything_is_written"
    GUARD = "a_server_of_the_tests_gets_a_high_limit_of_the_analysis_unless_the_test_names_one"
    LIMIT = "the_limit_of_the_tests_new_under_the_foreign_target_follows_the_measured_time_between_300_and_600_s"
    CASES = [
        ("the folder of a run is laid through whatever stands there", "src/main.rs", "            Ok(_) => return Err(io::ErrorKind::AlreadyExists.into()),\n            Err(_) => {}\n        }\n        fs::create_dir(&path)?;", "            Ok(_) => {}\n            Err(_) => {}\n        }\n        fs::create_dir_all(&path)?;", RUN),
        ("a folder left under the name of a run is kept and used", "src/main.rs", "            Ok(found) if found.is_dir() => fs::remove_dir_all(&path)?,\n            Ok(_) => return Err(io::ErrorKind::AlreadyExists.into()),\n            Err(_) => {}\n        }\n        fs::create_dir(&path)?;", "            Ok(found) if found.is_dir() => return Ok(Scratch(path)),\n            Ok(_) => return Err(io::ErrorKind::AlreadyExists.into()),\n            Err(_) => {}\n        }\n        fs::create_dir(&path)?;", RUN),
        ("only the six names are checked, not every entry", "src/main.rs", "                .find(|entry| entry.file_type().is_ok_and(|kind| kind.is_symlink()))", "                .find(|entry| entry.file_type().is_ok_and(|kind| kind.is_symlink() && false))", LINKS),
        ("the entries of shared are not looked at", "src/main.rs", "            [place.to_path_buf(), place.join(Self::SHARED)]\n", "            [place.to_path_buf()]\n", LINKS),
        ("the check refuses links only", "src/main.rs", "                true => !found.is_dir(),\n                false => !found.is_file(),", "                true => found.is_symlink(),\n                false => found.is_symlink(),", LINKS),
        ("a run without digits counts", "src/main.rs", "                !serial.is_empty() && serial.bytes().all(|digit| digit.is_ascii_digit())", "                serial.bytes().all(|digit| digit.is_ascii_digit())", NAMES),
        ("a mark of any length", "src/main.rs", "                                mark.len() == 16\n", "                                mark.len() >= 1\n", NAMES),
        ("a mark of any letters", "src/main.rs", ".all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))", ".all(|_| true)", NAMES),
        ("a mark with capitals", "src/main.rs", ".all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))", ".all(|digit| digit.is_ascii_hexdigit())", NAMES),
        ("a file named as a run is removed as well", "src/main.rs", "if ended && run.file_type().is_ok_and(|kind| kind.is_dir()) {", "if ended {", NAMES),
        ("an empty number counts", "src/main.rs", "let counted = !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit());", "let counted = number.bytes().all(|digit| digit.is_ascii_digit());", NAMES),
        ("the runs behind a lock never taken stay", "src/main.rs", "                if fs::symlink_metadata(folder.join(format!(\"{number}.lock\"))).is_err() {\n                    left(number);\n                }", "", NAMES),
        ("the runs behind a lock never taken go although a lock of the number lies there", "src/main.rs", "                if fs::symlink_metadata(folder.join(format!(\"{number}.lock\"))).is_err() {\n                    left(number);\n                }", "                left(number);", NAMES),
        ("a shell that hands its arguments on gets no limit", "tests/acceptance.rs", "&& (shelled || command.get_program() == Self::server().get_program())", "&& (command.get_program() == Self::server().get_program())", GUARD),
        ("any shell gets the limit", "tests/acceptance.rs", "        let shelled = command.get_program() == Self::SHELL\n", "        let shelled = true\n", GUARD),
        ("the limit of foreign-new without its upper bound", "testctl.py", "return max(self.FLOOR, min(self.CEILING, round(each * count * self.MARGIN)))", "return max(self.FLOOR, round(each * count * self.MARGIN))", LIMIT),
        ("the limit of foreign-new without the factor", "testctl.py", "round(each * count * self.MARGIN)", "round(each * count)", LIMIT),
    ]

    def __init__(self, root):
        self.root = root

    def told(self, test):
        done = subprocess.run(["cargo", "test", "--test", "acceptance", "--", "--exact", test], cwd=self.root, capture_output=True, text=True)
        lines = [line for line in (done.stdout + done.stderr).splitlines() if line.startswith("test ") or "panicked at" in line or line.startswith("error")]
        return "\n".join(line[:260] for line in lines[:6])

    def run(self):
        print(datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S"), open("/proc/loadavg").read().strip())
        for name, path, old, new, test in self.CASES:
            full = f"{self.root}/{path}"
            text = open(full).read()
            assert text.count(old) == 1, (name, text.count(old))
            open(full, "w").write(text.replace(old, new))
            try:
                print(f"mutation: {name}\n{self.told(test)}", flush=True)
            finally:
                open(full, "w").write(text)
        print("unchanged again:")
        for test in sorted({case[4] for case in self.CASES}):
            print(self.told(test), flush=True)
        print(datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S"), open("/proc/loadavg").read().strip())


Mutations(sys.argv[1]).run()

