import os, subprocess, sys
from pathlib import Path
F = 'Platform::HOST.nofollow | Platform::HOST.nonblock'
ALL = {
 'baseline': ('mark.len() == 16', 'mark.len() == 16'),
 'fresh-takes-a-link': ('            Ok(_) => return Err(io::ErrorKind::AlreadyExists.into()),\n            Err(_) => {}\n        }\n        fs::create_dir(&path)?;', '            Ok(_) => return Ok(Scratch(path)),\n            Err(_) => {}\n        }\n        fs::create_dir(&path)?;'),
 'fresh-keeps-a-folder': ('Ok(found) if found.is_dir() => fs::remove_dir_all(&path)?,', 'Ok(found) if found.is_dir() => return Ok(Scratch(path)),'),
 'fresh-create-all': ('            Err(_) => {}\n        }\n        fs::create_dir(&path)?;', '            Err(_) => {}\n        }\n        fs::create_dir_all(&path)?;'),
 'no-general-rule': ('.find(|entry| entry.file_type().is_ok_and(|kind| kind.is_symlink()))', '.find(|_| false)'),
 'rule-not-in-shared': ('[place.to_path_buf(), place.join(Self::SHARED)]', '[place.to_path_buf()]'),
 'rule-only-in-shared': ('[place.to_path_buf(), place.join(Self::SHARED)]', '[place.join(Self::SHARED)]'),
 'shim-follows': ('                .append(true)\n                .custom_flags(' + F + ')', '                .append(true)\n                .custom_flags(0)'),
 'text-follows': ('            .read(true)\n            .custom_flags(' + F + ')\n            .open(file);\n        if let Ok(mut file) = opened\n            && file.metadata().is_ok_and(|found| found.is_file())', '            .read(true)\n            .custom_flags(0)\n            .open(file);\n        if let Ok(mut file) = opened\n            && file.metadata().is_ok_and(|found| found.is_file())'),
 'serial-may-be-empty': ('!serial.is_empty() && serial.bytes()', 'serial.bytes()'),
 'capitals-in-the-mark': ("matches!(digit, b'0'..=b'9' | b'a'..=b'f')", 'digit.is_ascii_hexdigit()'),
 'number-may-be-empty': ('let counted = !number.is_empty() && number.bytes()', 'let counted = number.bytes()'),
 'pending-always-clears': ('if fs::symlink_metadata(folder.join(format!("{number}.lock"))).is_err() {', 'if true {'),
 'pending-never-clears': ('if fs::symlink_metadata(folder.join(format!("{number}.lock"))).is_err() {', 'if false {'),
 'cargo-lays-the-run-folder': ('        if !fs::symlink_metadata(&calls).is_ok_and(|found| found.is_dir()) {\n            return Err(io::ErrorKind::AlreadyExists.into());\n        }', '        fs::create_dir_all(&calls)?;'),
 'hex-any-length': ('mark.len() == 16', 'mark.len() >= 1'),
 'entry-of-any-kind-removed': ('if ended && run.file_type().is_ok_and(|kind| kind.is_dir()) {', 'if ended {'),
 'linked-only-links': ('                true => !found.is_dir(),\n                false => !found.is_file(),', '                true => found.is_symlink(),\n                false => found.is_symlink(),'),
}
TESTS = ['a_link_laid_where_the_folder_of_a_run_belongs_is_refused_and_a_folder_left_there_is_replaced', 'the_removal_of_the_runs_of_an_ended_server_takes_only_the_names_the_program_makes', 'a_link_in_the_folder_of_a_project_in_the_cache_is_refused_before_anything_is_written', 'a_run_an_ended_server_of_the_same_process_number_left_is_not_read', 'a_link_laid_where_the_copies_belong_is_not_followed_when_the_runs_of_ended_servers_are_removed']
tree, original, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
target = "/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a/r49/target"
text = original.read_text()
bad = [(n, text.count(o)) for n, (o, _) in ALL.items() if text.count(o) != 1]
assert not bad, bad
env = {k: v for k, v in os.environ.items() if k not in ("RUSTUP_TOOLCHAIN", "CARGO")}
try:
    for name, (old, new) in ALL.items():
        if sys.argv[4:] and name not in sys.argv[4:]: continue
        (tree / "src/main.rs").write_text(text.replace(old, new))
        r = subprocess.run(["cargo", "test", "-j", "6", "--target-dir", target, "--test", "acceptance", "--", "--exact", *TESTS, "--test-threads", "2"], cwd=tree, capture_output=True, text=True, env=env)
        (out / (name + ".log")).write_text(r.stdout + r.stderr)
        failed = [l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
        ran = "test result" in r.stdout
        load = open("/proc/loadavg").read().split()[0]
        print(name + ": " + ("KILLED by " + ", ".join(failed) if failed else ("SURVIVED " + [l for l in r.stdout.splitlines() if "test result" in l][0] if ran else "NOT RUN " + r.stderr[-300:])) + " (load " + load + ")", flush=True)
finally:
    (tree / "src/main.rs").write_text(text)
