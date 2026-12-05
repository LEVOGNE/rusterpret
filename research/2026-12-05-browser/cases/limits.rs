struct Limits;

impl Limits {
    fn turning(mut value: u64) -> u64 {
        loop {
            value = value.wrapping_mul(6364136223846793005).wrapping_add(1);
            if value == 0 {
                return 0;
            }
        }
    }

    fn nested(depth: u64) -> u64 {
        if depth == 0 {
            return 0;
        }
        1 + Self::nested(depth - 1)
    }

    fn heaped(size: u64) -> u64 {
        let bytes = vec![1u8; size as usize];
        bytes.len() as u64 + u64::from(bytes[bytes.len() - 1])
    }

    fn stacked(depth: u64) -> u64 {
        let block = [depth as u8; 65536];
        if depth == 0 {
            return u64::from(block[100]);
        }
        u64::from(block[200]) + Self::stacked(depth - 1)
    }

    fn counted(turns: u64) -> u64 {
        let mut sum = 0u64;
        for turn in 0..turns {
            sum = sum.wrapping_add(turn ^ (sum >> 3));
        }
        sum
    }
}

pub fn run(kind: u32, a: u64) -> u64 {
    match kind {
        0 => Limits::turning(a),
        1 => Limits::nested(a),
        2 => Limits::heaped(a),
        3 => Limits::stacked(a),
        4 => Limits::counted(a),
        _ => 0,
    }
}
