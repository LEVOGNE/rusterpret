import os, subprocess, sys
from pathlib import Path
ALL = {'baseline': ('    const GRACE: u32 = 128;', '    const GRACE: u32 = 128;'), 'no-grace': ('                match self.yielded > Limits::GRACE {', '                match true {'), 'beat-past-the-moment': ('                        Limits::BEAT.min(earliest.saturating_duration_since(Instant::now())),', '                        Limits::BEAT,'), 'no-beat': ('            Some(earliest) if self.queue.is_empty() => {\n                self.yielded', '            Some(earliest) if self.queue.is_empty() && false => {\n                self.yielded'), 'due-stale-after-a-wake': ('                self.waiting = kept;\n                self.due = self.sleeping.iter().map(|sleeper| sleeper.moment).min();', '                self.waiting = kept;'), 'count-kept-over-a-switch': ('        self.current = next;\n        self.yielded = 0;', '        self.current = next;'), 'due-kept-in-home': ('        self.sleeping.clear();\n        self.due = None;', '        self.sleeping.clear();'), 'beat-of-a-second': ('    const BEAT: Duration = Duration::from_millis(1);', '    const BEAT: Duration = Duration::from_millis(1000);')}
TESTS = ['threads_that_sleep_wake_in_the_order_of_their_times_and_the_machine_waits_once_for_all', 'a_page_sleeps_at_least_as_long_as_native_rust_and_ends_before_a_wait_past_ten_seconds', 'beside_a_sleeping_request_the_server_answers_and_a_client_that_left_ends_at_the_limit', 'waits_for_a_time_behind_the_interface_and_in_a_local_library_answer_as_in_the_page']
tree, original, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
target = "/srv/az5-runner/.az5-runner/tmp/7f3d8fcf01094c4fa22854356ba4fa8a/r48/mtarget"
text = original.read_text()
env = {k: v for k, v in os.environ.items() if k not in ("RUSTUP_TOOLCHAIN", "CARGO")}
try:
    for name, (old, new) in ALL.items():
        (tree / "src/main.rs").write_text(text.replace(old, new))
        r = subprocess.run(["cargo", "test", "-j", "6", "--target-dir", target, "--test", "acceptance", "--", "--exact", *TESTS, "--test-threads", "2"], cwd=tree, capture_output=True, text=True, env=env)
        (out / (name + ".log")).write_text(r.stdout + r.stderr)
        failed = [l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
        ran = "test result" in r.stdout
        print(name + ": " + ("KILLED by " + ", ".join(failed) if failed else ("SURVIVED" if ran else "NOT RUN " + r.stderr[-200:])), flush=True)
finally:
    (tree / "src/main.rs").write_text(text)
