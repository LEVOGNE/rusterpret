use std::collections::VecDeque;

trait Element: Copy + PartialEq + std::fmt::Debug {
    fn make(i: usize) -> Self;
    fn value(&self) -> u64;
}
impl Element for u8 {
    fn make(i: usize) -> u8 {
        (i * 7 + 1) as u8
    }
    fn value(&self) -> u64 {
        *self as u64
    }
}
impl Element for u16 {
    fn make(i: usize) -> u16 {
        (i * 257 + 3) as u16
    }
    fn value(&self) -> u64 {
        *self as u64
    }
}
impl Element for u32 {
    fn make(i: usize) -> u32 {
        (i as u32).wrapping_mul(2654435761)
    }
    fn value(&self) -> u64 {
        *self as u64
    }
}
impl Element for u64 {
    fn make(i: usize) -> u64 {
        (i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)
    }
    fn value(&self) -> u64 {
        *self
    }
}
impl Element for (u8, u16) {
    fn make(i: usize) -> (u8, u16) {
        (i as u8, (i * 3) as u16)
    }
    fn value(&self) -> u64 {
        self.0 as u64 * 65536 + self.1 as u64
    }
}
impl Element for [u8; 3] {
    fn make(i: usize) -> [u8; 3] {
        [i as u8, (i >> 8) as u8, (i * 5) as u8]
    }
    fn value(&self) -> u64 {
        u64::from(self[0]) | u64::from(self[1]) << 8 | u64::from(self[2]) << 16
    }
}
impl Element for u128 {
    fn make(i: usize) -> u128 {
        (i as u128 + 1) * 0x1_0000_0001_0000_0001_0000_0001
    }
    fn value(&self) -> u64 {
        (*self >> 64) as u64 ^ *self as u64
    }
}
impl Element for [u64; 5] {
    fn make(i: usize) -> [u64; 5] {
        [i as u64, 1, 2, 3, !(i as u64)]
    }
    fn value(&self) -> u64 {
        self[0].wrapping_mul(31).wrapping_add(self[4])
    }
}
impl Element for (u32, [u8; 21]) {
    fn make(i: usize) -> (u32, [u8; 21]) {
        (i as u32, [(i % 251) as u8; 21])
    }
    fn value(&self) -> u64 {
        self.0 as u64 * 256 + self.1[20] as u64
    }
}

struct Check {
    sum: u64,
    cases: u32,
    wrong: Vec<String>,
}
impl Check {
    fn expect<T: Element>(&mut self, what: &str, length: usize, k: usize, got: &[T], want: impl Fn(usize) -> usize) {
        let ok = got.iter().enumerate().all(|(i, v)| *v == T::make(want(i)));
        if !ok && self.wrong.len() < 6 {
            self.wrong.push(format!("{what} {} length {length} at {k}", std::any::type_name::<T>()));
        }
        self.sum = got.iter().fold(self.sum, |h, v| (h ^ v.value()).wrapping_mul(0x100000001b3));
        self.cases += 1;
    }
}
fn moves<T: Element>(check: &mut Check, lengths: &[usize]) {
    for &n in lengths {
        let original: Vec<T> = (0..n).map(T::make).collect();
        let points: Vec<usize> = if n <= 40 { (0..=n).collect() } else { vec![0, 1, 2, 3, 7, 8, 9, 15, 16, 17, n / 3, n / 2 - 1, n / 2, n / 2 + 1, n - 17, n - 16, n - 9, n - 8, n - 3, n - 2, n - 1, n] };
        for &k in &points {
            let mut v = original.clone();
            v.rotate_left(k);
            check.expect("rotate_left", n, k, &v, |i| (i + k) % n.max(1));
            let mut v = original.clone();
            v.rotate_right(k);
            check.expect("rotate_right", n, k, &v, |i| (i + n - k) % n.max(1));
            let mut v = original.clone();
            v[..k].reverse();
            check.expect("reverse prefix", n, k, &v, |i| if i < k { k - 1 - i } else { i });
            let mut v = original.clone();
            v.copy_within(k.., 0);
            check.expect("copy_within down", n, k, &v, |i| if i < n - k { i + k } else { i });
            let mut v = original.clone();
            v.copy_within(..n - k, k);
            check.expect("copy_within up", n, k, &v, |i| if i >= k { i - k } else { i });
            let mut v = original.clone();
            let (left, right) = v.split_at_mut(k);
            let common = left.len().min(right.len());
            left[..common].swap_with_slice(&mut right[..common]);
            check.expect("swap_with_slice", n, k, &v, |i| if i < common { i + k } else if i >= k && i < k + common { i - k } else { i });
            let mut v = original.clone();
            if k < n {
                let removed = v.remove(k);
                v.insert(0, removed);
                check.expect("remove insert", n, k, &v, |i| if i == 0 { k } else if i <= k { i - 1 } else { i });
                let mut d: VecDeque<T> = original.iter().copied().collect();
                d.rotate_left(k);
                d.push_front(T::make(n));
                let back = d.pop_back();
                let contiguous = d.make_contiguous().to_vec();
                check.expect("deque rotate", n, k, &contiguous, |i| if i == 0 { n } else { (i - 1 + k) % n });
                if back != Some(T::make((n - 1 + k) % n)) && check.wrong.len() < 6 {
                    check.wrong.push(format!("deque back {n} {k}"));
                }
            }
            let mut v = original.clone();
            let tail = v.split_off(k);
            let mut joined = tail;
            joined.extend_from_slice(&v);
            check.expect("split_off extend", n, k, &joined, |i| (i + k) % n.max(1));
            let mut v = original.clone();
            let drained: Vec<T> = v.drain(k / 2..k).collect();
            v.extend(drained);
            check.expect("drain extend", n, k, &v, |i| if i < k / 2 { i } else if i < n - (k - k / 2) { i + (k - k / 2) } else { i - (n - (k - k / 2)) + k / 2 });
            let mut v = original.clone();
            v.fill(T::make(k));
            v[k..].copy_from_slice(&original[k..]);
            check.expect("fill copy", n, k, &v, |i| if i < k { k } else { i });
            let mut a = original.clone();
            let mut b: Vec<T> = (0..n).map(|i| T::make(i + 1000)).collect();
            a[..k].swap_with_slice(&mut b[..k]);
            std::mem::swap(&mut a, &mut b);
            check.expect("swap vectors", n, k, &a, |i| if i < k { i } else { i + 1000 });
            let repeated = original[..k.min(5)].repeat(3);
            check.expect("repeat", n, k, &repeated, |i| i % k.min(5).max(1));
            let boxed: Box<[T]> = original[k..].into();
            let mut array_like = boxed.into_vec();
            array_like.truncate(array_like.len() / 2);
            array_like.shrink_to_fit();
            check.expect("boxed tail", n, k, &array_like, |i| i + k);
            check.cases += (original[k..] == original[k..]) as u32 + (original[..k] != original[..k]) as u32;
        }
    }
}

pub fn run(x: i32) -> String {
    let mut check = Check { sum: 0xcbf29ce484222325, cases: 0, wrong: Vec::new() };
    let groups: [&[usize]; 13] = [&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], &[13, 14, 15, 16, 17, 18, 19, 20, 24, 31, 32, 33], &[40, 63, 64, 65, 100], &[127, 128, 129, 255, 256, 257], &[300], &[511], &[512], &[513], &[1000], &[1023], &[1024], &[1025], &[4096]];
    let lengths = groups[(x / 9).rem_euclid(13) as usize];
    match x.rem_euclid(9) {
        0 => moves::<u8>(&mut check, lengths),
        1 => moves::<u16>(&mut check, lengths),
        2 => moves::<u32>(&mut check, lengths),
        3 => moves::<u64>(&mut check, lengths),
        4 => moves::<(u8, u16)>(&mut check, lengths),
        5 => moves::<[u8; 3]>(&mut check, lengths),
        6 => moves::<u128>(&mut check, lengths),
        7 => moves::<[u64; 5]>(&mut check, lengths),
        _ => moves::<(u32, [u8; 21])>(&mut check, lengths),
    }
    format!("{} cases, checksum {:016x}, wrong: {:?}", check.cases, check.sum, check.wrong)
}
