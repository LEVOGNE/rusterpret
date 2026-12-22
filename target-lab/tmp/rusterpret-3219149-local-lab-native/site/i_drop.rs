use mylib::D;
use std::cell::Cell;

pub fn run() -> String {
    let count = Cell::new(0);
    {
        let _list = vec![D(&count), D(&count)];
        let _maybe = Some(D(&count));
        let _boxed: Box<D> = Box::new(D(&count));
        let _tuple = (1u8, D(&count));
        let _array = [D(&count), D(&count)];
    }
    drop(D(&count));
    std::mem::drop(Some(Box::new(D(&count))));
    count.get().to_string()
}
