use std::hint::black_box;
use std::panic::catch_unwind;

fn told(name: &str, run: impl FnOnce() -> i64 + std::panic::UnwindSafe) {
    match catch_unwind(run) {
        Ok(value) => println!("{name}: {value}"),
        Err(_) => println!("{name}: panic"),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let (a, b) = (black_box(200u8), black_box(100u8));
    told("page a + b", move || (a + b) as i64);
    told("page sum of a slice", move || [a, b].iter().sum::<u8>() as i64);
    told("page sum of copied, as the library has it", move || {
        [a, b].iter().copied().sum::<u8>() as i64
    });
    told("page pow", move || b.pow(3) as i64);
    told("library plain_add", move || l::plain_add(a, b) as i64);
    told("library inline_add", move || l::inline_add(a, b) as i64);
    told("library generic_trait_add::<u8>", move || l::generic_trait_add(a, b) as i64);
    told("library generic_own::<u8>", move || l::generic_own(b) as i64);
    told("library sum_inside", move || l::sum_inside(&[a, b]) as i64);
    told("library sum_generic of the page", move || {
        l::sum_generic([a, b].into_iter()) as i64
    });
    told("library pow_inside", move || l::pow_inside(b) as i64);
    told("library pow_generic::<u8>", move || l::pow_generic(b) as i64);
    told("library shared", || l::shared() as i64);
    told("library closure_inside", move || l::closure_inside(b) as i64);
    told("library neg_inside", || l::neg_inside(black_box(-128)) as i64);
    told("library shl_inside", || l::shl_inside(black_box(1), black_box(9)) as i64);
}
