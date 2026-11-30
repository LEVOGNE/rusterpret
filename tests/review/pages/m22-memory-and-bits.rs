use std::cmp::Ordering;

fn ints<T>(v: T, w: T) -> String
where
    T: Copy + std::fmt::Debug + Bits,
{
    v.report(w)
}
trait Bits: Sized {
    fn report(self, other: Self) -> String;
}
macro_rules! bits {
    ($($t:ty),*) => {$(
        impl Bits for $t {
            fn report(self, o: $t) -> String {
                format!(
                    "{} {} {} {} {:x} {:x} {:x} {:x} {:?} {:?} {:?} {:?} {:?} {:?} {} {} {} {} {:?} {:?}",
                    self.count_ones(), self.leading_zeros(), self.trailing_zeros(), self.count_zeros(),
                    self.swap_bytes(), self.reverse_bits(), self.rotate_left(5), self.rotate_right(9),
                    self.checked_add(o), self.checked_mul(o), self.overflowing_sub(o), self.overflowing_mul(o),
                    self.checked_div(o), self.checked_rem(o),
                    self.saturating_add(o), self.saturating_sub(o), self.wrapping_shl(13), self.wrapping_shr(70),
                    self.checked_shl(200), self.checked_pow(3)
                )
            }
        }
    )*};
}
bits!(u8, i8, u16, i16, u32, i32, u64, i64, u128, i128, usize, isize);

fn bytes(seed: u32, len: usize) -> Vec<u8> {
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(12345);
    (0..len)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as u8
        })
        .collect()
}

pub fn run(x: i32) -> String {
    let s = x.rem_euclid(97) as u32;
    let mut out = Vec::new();
    out.push(ints(s as u8 ^ 0xa5, 3));
    out.push(ints(-(s as i8 % 100), -3));
    out.push(ints(s as u16 * 601, 77));
    out.push(ints(-(s as i16) * 300 - 1, 0));
    out.push(ints(s.wrapping_mul(0x9e37_79b9), 65537));
    out.push(ints(-(s as i32) * 7_654_321, -1));
    out.push(ints(s as u64 * 0x0123_4567_89ab_cdef, 1 << 40));
    out.push(ints(i64::MIN + s as i64, -1));
    out.push(ints((s as u128 + 1) << 99 | 0xffff, 3 << 60));
    out.push(ints(i128::MIN + s as i128, -1));
    out.push(ints(s as usize * 0xdead_beef, 9));
    out.push(ints(-(s as isize) - 5, 2));
    let data = bytes(s, 300);
    let other = bytes(s, 300);
    let mut changed = data.clone();
    changed[257] ^= 1;
    out.push(format!("{} {} {:?} {:?}", data == other, data == changed, data.cmp(&changed), data[..100].cmp(&data[..99])));
    for offset in [0usize, 1, 3, 7, 8, 13] {
        let window = &data[offset..offset + 40 + offset];
        out.push(format!(
            "{} {:?} {:?} {} {} {:?}",
            window.iter().map(|b| *b as u32).sum::<u32>(),
            window.iter().position(|b| *b == window[window.len() - 1]),
            window.iter().rposition(|b| *b == window[0]),
            window.contains(&0x41),
            window.len(),
            window.partial_cmp(&data[offset + 1..offset + 41])
        ));
    }
    let arrays: ([u8; 33], [u8; 33]) = (std::array::from_fn(|i| data[i]), std::array::from_fn(|i| other[i + (s as usize % 2)]));
    out.push(format!("{} {}", arrays.0 == arrays.1, arrays.0 == arrays.0));
    let words: [u64; 5] = std::array::from_fn(|i| data[i] as u64 * 0x0101_0101_0101_0101);
    out.push(format!("{} {:?}", words == words, words.cmp(&[words[0], words[1], words[2], words[3], words[4] ^ 1])));
    let text: String = (0..200).map(|i| ['a', 'é', '日', '\u{1F600}', ' ', 'Z'][(data[i] % 6) as usize]).collect();
    for offset in [0usize, 1, 2, 5] {
        let start = text.char_indices().nth(offset).map_or(0, |(i, _)| i);
        let part = &text[start..];
        out.push(format!(
            "{} {} {:?} {:?} {:?} {} {} {}",
            part.len(),
            part.chars().count(),
            part.find('日'),
            part.rfind("é "),
            part.find("Z\u{1F600}a"),
            part.len() % 7,
            part.to_uppercase().len(),
            part.bytes().filter(|b| b.is_ascii_uppercase()).count()
        ));
        out.push(format!("{}", std::str::from_utf8(&part.as_bytes()[..part.len() - 1]).map_or_else(|e| e.valid_up_to(), |t| t.len())));
    }
    let long_ascii = "The quick brown fox jumps over the lazy dog. ".repeat(9);
    out.push(format!(
        "{} {:?} {:?} {} {} {}",
        long_ascii.len(),
        long_ascii.find("lazy dog. The"),
        long_ascii.rfind('q'),
        long_ascii.to_ascii_uppercase().matches("FOX").count(),
        long_ascii.eq_ignore_ascii_case(&long_ascii.to_ascii_lowercase()),
        long_ascii.split(' ').filter(|w| w.len() > 4).count()
    ));
    let mut memory = [0u64; 12];
    unsafe {
        let base = memory.as_mut_ptr();
        std::ptr::write_bytes(base.add(1), 0xab, 3);
        std::ptr::copy_nonoverlapping(base.add(1), base.add(6), 2);
        std::ptr::write_volatile(base.add(9), std::ptr::read_volatile(base.add(2)) ^ 0xff);
        std::ptr::swap_nonoverlapping(base, base.add(10), 2);
        let unaligned = (base as *mut u8).add(3) as *mut u32;
        unaligned.write_unaligned(0x1234_5678);
        memory[11] = unaligned.read_unaligned() as u64 + ((base as *const u8).add(3) as *const u16).read_unaligned() as u64;
    }
    out.push(format!("{memory:x?}"));
    let mut filled = vec![0u32; 37];
    filled.fill(s);
    filled[5..20].fill_with(|| 7);
    filled.rotate_left(11);
    filled[3..30].reverse();
    filled.swap(0, 36);
    filled.copy_within(2..9, 20);
    out.push(format!("{} {:?}", filled.iter().sum::<u32>(), &filled[18..28]));
    let mut sortable: Vec<u32> = data.iter().map(|b| *b as u32 * 131 % 1009).collect();
    sortable.sort_unstable();
    let position = sortable.binary_search(&sortable[150]).is_ok();
    sortable.dedup();
    let point = sortable.partition_point(|v| *v < 500);
    let (low, middle, high) = sortable.select_nth_unstable(40);
    out.push(format!("{position} {} {} {} {point}", low.len(), middle, high.len()));
    let floats: Vec<f64> = data.iter().take(40).map(|b| (*b as f64 - 128.0) / 7.0).collect();
    let mut sorted = floats.clone();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let max = floats.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ordering: Vec<Ordering> = floats.windows(2).take(5).map(|w| w[0].partial_cmp(&w[1]).unwrap()).collect();
    out.push(format!("{:x} {:x} {ordering:?} {}", sorted[0].to_bits(), max.to_bits(), floats.iter().map(|f| f.round_ties_even() as i64).sum::<i64>()));
    out.push(format!("{} {} {}", u8::midpoint(200, 250), i32::midpoint(-7, s as i32), (s as u64).isqrt()));
    out.push(format!("{:?} {:?}", (s as f32 + 0.5).classify(), unsafe { (s as f64 * 1.5).to_int_unchecked::<u16>() }));
    out.join(" ")
}
