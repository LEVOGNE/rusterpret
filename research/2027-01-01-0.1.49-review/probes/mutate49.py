import os, subprocess, sys
from pathlib import Path
ALL = {
 'baseline': ('mark.len() == 16', 'mark.len() == 16'),
 'hex-any-length': ('mark.len() == 16', 'mark.len() >= 1'),
 'mark-any-letters': ('                                    && mark.bytes().all(|digit| digit.is_ascii_hexdigit())\n', ''),
 'paths-without-number': ('                                        .strip_prefix(&runs)\n                                        .and_then(|rest| rest.strip_suffix(Self::PATHS))', '                                        .strip_suffix(Self::PATHS)'),
 'entry-of-any-kind-removed': ('if ended && run.file_type().is_ok_and(|kind| kind.is_dir()) {', 'if ended {'),
 'kept-folder-followed': ('                if !fs::symlink_metadata(kept).is_ok_and(|found| found.is_dir()) {\n                    continue;\n                }\n', ''),
 'own-number-not-cleared': ('        left(&own);\n        for entry in fs::read_dir(folder)', '        for entry in fs::read_dir(folder)'),
 'copies-not-cleared': ('for kept in [folder, copies.as_path()] {', 'for kept in [folder] {'),
 'number-as-prefix': ('let runs = format!("{number}-");', 'let runs = format!("{number}");'),
 'linked-never': ('            .find(|(path, folder)| other(path, *folder))\n            .map(|(path, _)| path)\n    }', '            .find(|(path, folder)| false && other(path, *folder))\n            .map(|(path, _)| path)\n    }'),
 'linked-only-links': ('                true => !found.is_dir(),\n                false => !found.is_file(),', '                true => found.is_symlink(),\n                false => found.is_symlink(),'),
 'linked-after-the-claim': ('        self.reserved(&place.join(Self::CALLS))?;\n        Ok(Scratch(place.join(Self::COPIES).join(name)))', '        Ok(Scratch(place.join(Self::COPIES).join(name)))'),
 'note-always-the-parent': ('            server\n                .parse()\n                .unwrap_or_else(|_| std::os::unix::process::parent_id()),', '            std::os::unix::process::parent_id(),'),
 'note-zero-on-nonsense': ('                .unwrap_or_else(|_| std::os::unix::process::parent_id()),', '                .unwrap_or(0),'),
}
TESTS = ['a_run_an_ended_server_of_the_same_process_number_left_is_not_read', 'a_link_laid_where_the_copies_belong_is_not_followed_when_the_runs_of_ended_servers_are_removed', 'a_snapshot_is_for_its_owner_alone_and_the_next_start_removes_what_a_killed_server_left', 'what_an_ended_server_left_in_the_place_of_the_build_folder_of_the_call_for_the_marks_is_removed_first', 'a_link_in_the_folder_of_a_project_in_the_cache_is_refused_before_anything_is_written', 'an_analysis_process_whose_server_is_gone_when_it_starts_ends_before_it_reads_a_job']
tree, original, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
only = sys.argv[4:]
target = "/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a/r49/target"
text = original.read_text()
for name, (old, new) in ALL.items():
    assert text.count(old) == 1, (name, text.count(old))
env = {k: v for k, v in os.environ.items() if k not in ("RUSTUP_TOOLCHAIN", "CARGO")}
env["RUSTERPRET_CACHE"] = str(out / "cache")
try:
    for name, (old, new) in ALL.items():
        if only and name not in only: continue
        (tree / "src/main.rs").write_text(text.replace(old, new))
        r = subprocess.run(["cargo", "test", "-j", "4", "--target-dir", target, "--test", "acceptance", "--", "--exact", *TESTS, "--test-threads", "2"], cwd=tree, capture_output=True, text=True, env=env)
        (out / (name + ".log")).write_text(r.stdout + r.stderr)
        failed = [l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
        ran = "test result" in r.stdout
        print(name + ": " + ("KILLED by " + ", ".join(failed) if failed else ("SURVIVED " + [l for l in r.stdout.splitlines() if "test result" in l][0] if ran else "NOT RUN " + r.stderr[-300:])), flush=True)
finally:
    (tree / "src/main.rs").write_text(text)
