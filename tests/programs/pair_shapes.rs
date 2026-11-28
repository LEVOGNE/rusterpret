fn built(x: i32) -> (i32, bool) {
    (x, x > 0)
}

fn borrowed(pair: &(i32, bool)) -> i32 {
    if pair.1 { pair.0 } else { 7 }
}

fn nested(outer: ((i32, bool), i32)) -> i32 {
    if outer.0.1 { outer.0.0 } else { outer.1 }
}

fn swapped(pair: (bool, i32)) -> i32 {
    if pair.0 { pair.1 } else { 5 }
}

pub fn run(x: i32) -> i32 {
    let local = (x, x < 100);
    let copy = local;
    let returned = built(x);
    let (number, positive) = returned;
    let mut total = 0;
    if copy.1 {
        total = total + copy.0;
    }
    if positive {
        total = total - number;
    }
    if returned.1 {
        total = total + 3;
    }
    total + borrowed(&local) + nested((local, 11)) + swapped((x > 2, 13))
}
