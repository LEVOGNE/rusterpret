use std::collections::{HashMap, HashSet};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime};

pub fn run(x: i32) -> i32 {
    match x {
        0 => {
            std::thread::sleep(Duration::from_millis(0));
            0
        }
        1 => {
            std::thread::yield_now();
            1
        }
        2 => std::thread::available_parallelism().map_or(0, |n| (n.get() > 0) as i32) + 1,
        3 => {
            let start = Instant::now();
            (start.elapsed() < Duration::from_secs(3600)) as i32 + 2
        }
        4 => (SystemTime::now() > SystemTime::UNIX_EPOCH) as i32 + 3,
        5 => (std::process::id() > 0) as i32 + 4,
        6 => {
            let (sender, receiver) = mpsc::channel();
            sender.send(x).unwrap();
            sender.send(x + 1).unwrap();
            drop(sender);
            receiver.iter().sum()
        }
        7 => {
            let (sender, receiver) = mpsc::sync_channel(2);
            sender.send(x).unwrap();
            receiver.try_recv().unwrap_or(-1) + receiver.try_recv().unwrap_or(-1)
        }
        8 => {
            let pair = (Mutex::new(true), Condvar::new());
            let guard = pair.0.lock().unwrap();
            let guard = pair.1.wait_while(guard, |pending| !*pending).unwrap();
            pair.1.notify_all();
            *guard as i32 + 7
        }
        9 => {
            let barrier = Arc::new(Barrier::new(1));
            barrier.wait().is_leader() as i32 + 8
        }
        10 => {
            let mut map: HashMap<String, i32> = HashMap::new();
            for i in 0..50 {
                map.insert(format!("k{i}"), i);
            }
            let set: HashSet<i32> = map.values().copied().collect();
            map["k7"] + set.len() as i32 + map.keys().map(|k| k.len() as i32).sum::<i32>()
        }
        11 => {
            let state = std::collections::hash_map::RandomState::new();
            use std::hash::BuildHasher;
            (state.hash_one(5) == state.hash_one(5)) as i32 + 10
        }
        12 => std::env::consts::OS.len() as i32 + std::env::consts::ARCH.len() as i32,
        13 => cfg!(debug_assertions) as i32 * 10 + cfg!(target_pointer_width = "64") as i32 + cfg!(miri) as i32 * 100 + cfg!(test) as i32 * 1000,
        14 => {
            let location = std::panic::Location::caller();
            location.file().len() as i32
        }
        15 => std::mem::size_of::<usize>() as i32 + std::mem::align_of::<u128>() as i32,
        16 => {
            let mut line = String::new();
            let read = std::io::stdin().read_line(&mut line).map(|n| n as i32).unwrap_or(-1);
            (read >= -1) as i32 + 15
        }
        17 => {
            let scoped = std::thread::scope(|_| 17);
            scoped
        }
        _ => x,
    }
}
