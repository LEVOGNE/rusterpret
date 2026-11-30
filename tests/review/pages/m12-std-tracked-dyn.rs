use std::ops::{Index, IndexMut};

struct Table(Vec<i32>);
impl Index<usize> for Table {
    type Output = i32;
    fn index(&self, at: usize) -> &i32 {
        &self.0[at]
    }
}
impl IndexMut<usize> for Table {
    fn index_mut(&mut self, at: usize) -> &mut i32 {
        &mut self.0[at]
    }
}

pub fn run(x: i32) -> i32 {
    let list = vec![x, 2, 3];
    let mut table = Table(vec![x, 5, 6]);
    match x {
        0 => {
            let dynamic: &dyn Index<usize, Output = i32> = &list;
            dynamic[1]
        }
        1 => {
            let dynamic: &dyn Index<usize, Output = i32> = &table;
            dynamic[2]
        }
        2 => {
            let dynamic: &mut dyn IndexMut<usize, Output = i32> = &mut table;
            dynamic[1] += 10;
            dynamic[1]
        }
        3 => {
            let dynamic: &dyn Index<usize, Output = i32> = &list;
            *dynamic.index(2)
        }
        4 => {
            let f: fn(&Vec<i32>, usize) -> &i32 = Index::index;
            *f(&list, 1)
        }
        5 => {
            let boxed: Box<dyn Index<usize, Output = i32>> = Box::new([x, 8, 9]);
            boxed[2]
        }
        6 => {
            let drop_it: unsafe fn(*mut String) = std::ptr::drop_in_place::<String>;
            let mut text = std::mem::ManuallyDrop::new(String::from("dropped by pointer"));
            unsafe { drop_it(&mut *text) };
            6
        }
        7 => {
            let send: Box<dyn Send> = Box::new(String::from("only an auto trait"));
            let size = std::mem::size_of_val(&*send) as i32;
            drop(send);
            size
        }
        8 => {
            let dynamic: &dyn Index<usize, Output = i32> = &list;
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dynamic[7]));
            caught.is_err() as i32
        }
        _ => x,
    }
}
