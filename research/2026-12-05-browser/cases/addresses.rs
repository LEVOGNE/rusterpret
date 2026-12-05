use std::alloc::{self, Layout};

struct Addresses;

impl Addresses {
    fn indexed(index: u64) -> u64 {
        let values = vec![11u64, 22, 33];
        values[index as usize]
    }

    fn ranged(from: u64) -> u64 {
        let values = [1u8, 2, 3, 4];
        values[from as usize..].len() as u64
    }

    fn reserved(size: u64) -> u64 {
        let mut bytes: Vec<u8> = Vec::with_capacity(size as usize);
        for value in 0..200u8 {
            bytes.push(value);
        }
        bytes.iter().map(|byte| u64::from(*byte)).sum::<u64>() + bytes.capacity() as u64
    }

    fn zeroed(size: u64) -> u64 {
        let bytes = vec![0u8; size as usize];
        bytes.len() as u64 + u64::from(bytes[bytes.len() / 2])
    }

    fn far(offset: u64) -> u64 {
        let kept = 7u64;
        let place = (&raw const kept as usize).wrapping_add(offset as usize) as *const u64;
        unsafe { place.read() }
    }

    fn filled(count: u64) -> u64 {
        let mut bytes = [0u8; 16];
        unsafe { std::ptr::write_bytes(bytes.as_mut_ptr(), 1, count as usize) };
        bytes.iter().map(|byte| u64::from(*byte)).sum()
    }

    fn copied(count: u64) -> u64 {
        let from = [3u8; 16];
        let mut to = [0u8; 16];
        unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), to.as_mut_ptr(), count as usize) };
        to.iter().map(|byte| u64::from(*byte)).sum()
    }

    fn at(address: u64) -> u64 {
        let place = address as *const u64;
        unsafe { place.read_volatile() }
    }

    fn laid(size: u64) -> u64 {
        let Ok(layout) = Layout::from_size_align(size as usize, 8) else {
            return 1;
        };
        let place = unsafe { alloc::alloc(layout) };
        if place.is_null() {
            return 2;
        }
        unsafe { alloc::dealloc(place, layout) };
        3
    }

    fn grown(size: u64) -> u64 {
        let mut text = String::new();
        while (text.len() as u64) < size {
            text.push_str("0123456789abcdef");
        }
        text.bytes().fold(text.len() as u64, |sum, byte| {
            sum.wrapping_mul(31).wrapping_add(u64::from(byte))
        })
    }

    fn sliced(length: u64) -> u64 {
        let values = [5u64, 6, 7, 8];
        let wide = unsafe { std::slice::from_raw_parts(values.as_ptr(), length as usize) };
        wide.len() as u64 + wide[(length as usize).min(4) - 1]
    }

    fn stepped(index: u64) -> u64 {
        let values = [5u64, 6, 7, 8];
        let place = values.as_ptr().wrapping_add(index as usize);
        unsafe { place.read() }
    }

    fn limits(kind: u64) -> u64 {
        match kind {
            0 => usize::MAX as u64,
            1 => (usize::MAX as u64).count_ones().into(),
            2 => isize::MIN as u64,
            3 => std::mem::size_of::<*const u8>() as u64,
            4 => std::mem::align_of::<u128>() as u64,
            5 => (usize::MAX / 3) as u64,
            _ => 0,
        }
    }
}

pub fn run(kind: u32, a: u64) -> u64 {
    match kind {
        0 => Addresses::indexed(a),
        1 => Addresses::ranged(a),
        2 => Addresses::reserved(a),
        3 => Addresses::zeroed(a),
        4 => Addresses::far(a),
        5 => Addresses::filled(a),
        6 => Addresses::copied(a),
        7 => Addresses::at(a),
        8 => Addresses::laid(a),
        9 => Addresses::grown(a),
        10 => Addresses::sliced(a),
        11 => Addresses::stepped(a),
        12 => Addresses::limits(a),
        _ => 0,
    }
}
