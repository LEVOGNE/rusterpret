import subprocess
import sys
from pathlib import Path


class Mutations:
    TESTS = ["threads_give", "a_page_whose_threads", "the_limits_of_threads"]
    CASES = [
        ("thread-local values shared by all threads",
         "                Some(address) => *address,\n                None => u64::from_le_bytes(*home),",
         "                Some(_) | None => u64::from_le_bytes(*home),"),
        ("the address of a thread-local static from the pool of constants again",
         "                let slot = self.owner.cell(*definition);",
         "                let address = self.owner.fixed(*definition);\n                let slot = self.owner.scalar(&address.to_le_bytes());"),
        ("a wake that wakes nobody",
         "                    if waited == address && woken < wanted {",
         "                    if waited == address && woken > wanted {"),
        ("a wake of one that wakes all",
         "                    if waited == address && woken < wanted {",
         "                    if waited == address && wanted > 0 {"),
        ("a wake of all that wakes one",
         "                let wanted = (value as u32 as i32).max(0) as usize;",
         "                let wanted = (value as u32 as i32).clamp(0, 1) as usize;"),
        ("a wait that does not compare the expected value",
         "                if found as u32 != value as u32 {",
         "                if found as u32 != value as u32 && found == u64::MAX {"),
        ("join returns before the thread ended",
         "                        self.pace = Pace::Join(awaited);\n                        Err(Fault::Parked)",
         "                        Ok(())"),
        ("no deadlock is found, the waiting thread runs on",
         "        let next = self.queue.pop_front().ok_or(Fault::Deadlock)?;",
         "        let next = self.queue.pop_front().unwrap_or(self.current);"),
        ("the stack of a child has no end",
         "            ceiling,\n            stack: (stack, size),",
         "            ceiling: usize::MAX,\n            stack: (stack, size),"),
        ("destructors of a child never run",
         "        if let Some((destructor, subject)) = self.deferred.pop() {\n            let function = Self::callee(self.program, destructor)?;\n            let subject",
         "        if let Some((destructor, subject)) = self.deferred.pop().filter(|_| stack == 0) {\n            let function = Self::callee(self.program, destructor)?;\n            let subject"),
        ("the state of panics shared by all threads",
         "        std::mem::swap(&mut self.panics, &mut strand.panics);\n", ""),
        ("the payloads in flight shared by all threads",
         "        std::mem::swap(&mut self.flights, &mut strand.flights);\n", ""),
        ("errno shared by all threads",
         "        std::mem::swap(&mut self.errno, &mut strand.errno);\n", ""),
        ("the queue last in, first out",
         "        let next = self.queue.pop_front().ok_or(Fault::Deadlock)?;",
         "        let next = self.queue.pop_back().ok_or(Fault::Deadlock)?;"),
        ("the start of a thread refused on Linux again",
         "            .find(|(path, _)| *path == name && !(threaded && *path == Self::SPAWN));",
         "            .find(|(path, _)| *path == name && (threaded || *path != Self::SPAWN));"),
        ("a parked thread runs its host function again",
         "                            self.frames[top].pc = pc as u32 + 1;",
         "                            self.frames[top].pc = pc as u32;"),
        ("the same thread number for every thread",
         "                    let number = u64::from(std::process::id()) + self.own() - Strand::FIRST;",
         "                    let number = u64::from(std::process::id());"),
        ("no limit of the number of threads",
         "        if living >= Strand::LIMIT {",
         "        if living >= usize::MAX {"),
        ("the limit of memory ends the request instead of answering EAGAIN",
         "            Ok(stack) => stack,\n            Err(Fault::Memory(_)) => return Ok(again),",
         "            Ok(stack) => stack,\n            Err(Fault::Memory(limit)) if again == 0 => return Err(Fault::Memory(limit)),"),
        ("dlsym answers null for every name",
         "                match handle == 0 && known {",
         "                match handle == 0 {"),
        ("dlsym answers null for every handle",
         "                match handle == 0 && known {",
         "                match known {"),
        ("a yield that changes nothing",
         "                self.pace = Pace::Ready;\n                Err(Fault::Parked)",
         "                Ok(())"),
        ("a wait with a limit of time waits without it",
         "            (Host::WAIT, Some(0)) => {",
         "            (Host::WAIT, Some(_)) => {"),
        ("the stack of a child is not given back",
         "        self.release(stack, size, Strand::ALIGN);\n        let (block, room, align)",
         "        let (block, room, align)"),
        ("a join of the own thread waits",
         "                    _ if thread == self.own() => self.write(target, 4, Host::DEADLOCK),\n", ""),
        ("pthread_join ignores where the value of the thread should go",
         "                if taken != 0 {", "                if taken != 0 && thread == 0 {"),
        ("the rows of threads are rows on macOS too",
         "        Self::system(name).filter(|_| !(darwin && Self::THREADS.contains(&name)))",
         "        Self::system(name).filter(|_| !(darwin && name.is_empty()))"),
        ("an entry of a thread that ended and was joined is never used again",
         "        self.strands[index].serial = 0;\n        self.spare.push(index);",
         "        self.strands[index].serial = 0;"),
        ("a thread that was detached keeps its entry",
         "        let mut awaited = self.strands[current].loose;",
         "        let mut awaited = false;"),
        ("pthread_self answers the same for every thread",
         "            Host::Myself => self.write(target, 8, self.own()),",
         "            Host::Myself => self.write(target, 8, Strand::FIRST),"),
    ]

    def __init__(self, only):
        self.only = only
        self.source = Path("src/main.rs")

    def run(self):
        original = self.source.read_text()
        try:
            for number, (name, old, new) in enumerate(self.CASES):
                if self.only and number not in self.only:
                    continue
                if original.count(old) != 1:
                    print(f"{number} {name}: pattern found {original.count(old)} times", flush=True)
                    continue
                self.source.write_text(original.replace(old, new))
                print(f"{number} {name}: {self.test()}", flush=True)
        finally:
            self.source.write_text(original)

    def test(self):
        try:
            ran = subprocess.run(["cargo", "test", "--test", "acceptance", "--"] + self.TESTS,
                                 capture_output=True, text=True, timeout=1500)
        except subprocess.TimeoutExpired:
            return "no end within 1500 s"
        unit = subprocess.run(["cargo", "test", "--bin", "rusterpret", "limits"], capture_output=True, text=True)
        ran.stdout += unit.stdout
        lines = [line for line in (ran.stdout + ran.stderr).splitlines()
                 if line.startswith("test result") or line.endswith("FAILED")
                 or line.startswith("error[") or line.startswith("error: could not compile")]
        return " | ".join(lines)[:400]


Mutations({int(number) for number in sys.argv[1:]}).run()
