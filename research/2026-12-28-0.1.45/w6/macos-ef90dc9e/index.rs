use std::fmt;

struct Endless;

impl fmt::Display for Endless {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut n = 0u64;
        loop {
            n = n.wrapping_add(1);
            if n == u64::MAX {
                return Ok(());
            }
        }
    }
}

const MARK: &str = "thirty-seven bytes stand in a buffer.";

fn deep(n: u64) -> u64 {
    if n == 0 {
        print!("head\nrest ");
        print!("more\n");
        return 0;
    }
    deep(n - 1) + 1
}

static BLOCK: [u8; 1 << 20] = {
    let mut block = [b'y'; 1 << 20];
    let mut at = 63;
    while at < block.len() {
        block[at] = b'\n';
        at += 64;
    }
    block
};

fn filled(total: usize) {
    use std::io::Write;
    let block = &BLOCK;
    let mut out = std::io::stdout();
    let mut left = total;
    while left > 0 {
        let part = left.min(block.len());
        out.write_all(&block[..part]).expect("written");
        left -= part;
    }
}

pub fn run(x: u64) -> u64 {
    match x {
        1 => {
            print!("{}", Endless);
            0
        }
        2 => {
            print!("open {}", Endless);
            0
        }
        3 => {
            print!("line\nrest {}", Endless);
            0
        }
        4 => {
            print!("{}{}", "w".repeat(1500), Endless);
            0
        }
        5 => {
            print!("{}tail {}", "w".repeat(1020), Endless);
            0
        }
        6 => {
            filled((64 << 20) - 5);
            print!("tail-mark");
            print!("{}", "z".repeat(2000));
            0
        }
        7 => {
            filled((64 << 20) - 8);
            print!("head\nrest");
            print!("more\n");
            0
        }
        11 => {
            let mut n = 0u64;
            loop {
                n = n.wrapping_add(1);
                if n == u64::MAX {
                    return n;
                }
            }
        }
        12 => {
            print!("held by the lock {}", Endless);
            0
        }
        980..=1099 => {
            print!("{MARK}");
            deep(x - 100)
        }
        _ => 0,
    }
}
