use std::thread;

unsafe extern "C" {
    fn sched_getaffinity(process: i32, length: usize, mask: *mut u64) -> i32;
    fn getpid() -> i32;
}

struct Cores;

impl Cores {
    const WORDS: usize = 16;

    fn asked(process: i32, length: usize) -> String {
        let mut mask = [u64::MAX; Self::WORDS];
        let answer = unsafe { sched_getaffinity(process, length, mask.as_mut_ptr()) };
        let failure = match answer {
            0 => None,
            _ => std::io::Error::last_os_error().raw_os_error(),
        };
        let written = mask.iter().filter(|word| **word != u64::MAX).count();
        let set: u32 = mask
            .iter()
            .filter(|word| **word != u64::MAX)
            .map(|word| word.count_ones())
            .sum();
        format!("{answer} {failure:?} {written} {set} {}", mask[0] & 1)
    }

    fn counted() -> String {
        format!("{:?}", thread::available_parallelism().map(|count| count.get()))
    }

    fn shared(x: u64) -> String {
        let workers = thread::available_parallelism().map_or(0, |count| count.get());
        let handles: Vec<thread::JoinHandle<u64>> = (0..workers as u64)
            .map(|index| thread::spawn(move || x + index))
            .collect();
        let sum: u64 = handles
            .into_iter()
            .map(|handle| handle.join().unwrap_or(0))
            .sum();
        format!("{workers} {sum}")
    }
}

pub fn run(case: i32, x: u64) -> String {
    match case {
        0 => Cores::counted(),
        1 => Cores::asked(0, 8),
        2 => Cores::asked(0, 8 * Cores::WORDS),
        3 => Cores::asked(0, 0),
        4 => Cores::asked(0, 12),
        5 => Cores::asked(0, 4),
        6 => Cores::asked(0, 64),
        7 => Cores::shared(x),
        8 => format!("{} {}", Cores::counted(), Cores::counted()),
        9 => Cores::asked(unsafe { getpid() }, 8),
        10 => Cores::asked(1, 8),
        _ => x.to_string(),
    }
}
