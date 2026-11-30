use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::pin::Pin;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, RwLock};

trait Speak {
    fn speak(&self) -> String;
    fn louder(&mut self);
}
#[derive(Debug)]
struct Dog(u8);
impl Speak for Dog {
    fn speak(&self) -> String {
        "w".repeat(self.0 as usize)
    }
    fn louder(&mut self) {
        self.0 += 1;
    }
}
struct Wrapper<T: ?Sized> {
    before: u16,
    value: T,
}

pub fn run(x: i32) -> String {
    let n = x.rem_euclid(4) as u8 + 1;
    match x.rem_euclid(24) {
        0 => {
            let cell: Rc<RefCell<dyn Speak>> = Rc::new(RefCell::new(Dog(n)));
            cell.borrow_mut().louder();
            cell.borrow().speak()
        }
        1 => {
            let boxed: Box<RefCell<dyn Speak>> = Box::new(RefCell::new(Dog(n)));
            boxed.borrow_mut().louder();
            boxed.borrow().speak()
        }
        2 => {
            let lock: Arc<Mutex<dyn Speak>> = Arc::new(Mutex::new(Dog(n)));
            lock.lock().unwrap().louder();
            lock.lock().unwrap().speak()
        }
        3 => {
            let lock: Arc<RwLock<dyn Speak + Send + Sync>> = Arc::new(RwLock::new(Dog(n)));
            lock.write().unwrap().louder();
            lock.read().unwrap().speak()
        }
        4 => {
            let strong: Rc<dyn Speak> = Rc::new(Dog(n));
            let weak: Weak<dyn Speak> = Rc::downgrade(&strong);
            let sized_weak: Weak<Dog> = Weak::new();
            let dangling: Weak<dyn Speak> = sized_weak;
            format!("{} {}", weak.upgrade().map_or(String::new(), |s| s.speak()), dangling.upgrade().is_none())
        }
        5 => {
            let mut dog = Dog(n);
            let pointer: NonNull<dyn Speak> = NonNull::from(&mut dog);
            unsafe {
                (*pointer.as_ptr()).louder();
                pointer.as_ref().speak()
            }
        }
        6 => {
            let pinned: Pin<Box<dyn Speak>> = Box::pin(Dog(n));
            let shared: Pin<Rc<dyn Speak>> = Rc::pin(Dog(n + 1));
            let arc: Pin<Arc<dyn Speak>> = Arc::pin(Dog(n + 2));
            format!("{} {} {}", pinned.speak(), shared.speak(), arc.speak())
        }
        7 => {
            let array: Box<[u8; 3]> = Box::new([n, 2, 3]);
            let slice: Box<[u8]> = array;
            let rc_array: Rc<[u8; 2]> = Rc::new([n, 9]);
            let rc_slice: Rc<[u8]> = rc_array;
            let arc_slice: Arc<[String]> = Arc::new([String::from("a"), String::from("b")]);
            format!("{slice:?} {rc_slice:?} {}", arc_slice.len())
        }
        8 => {
            let wrapper: Box<Wrapper<[u8; 3]>> = Box::new(Wrapper { before: 7, value: [n, 2, 3] });
            let unsized_wrapper: Box<Wrapper<[u8]>> = wrapper;
            let reference: &Wrapper<[u8]> = &Wrapper { before: 8, value: [1u8, 2] };
            format!("{} {:?} {} {}", unsized_wrapper.before, &unsized_wrapper.value, reference.value.len(), std::mem::size_of_val(reference))
        }
        9 => {
            let wrapper: Rc<Wrapper<Dog>> = Rc::new(Wrapper { before: 1, value: Dog(n) });
            let dynamic: Rc<Wrapper<dyn Speak>> = wrapper;
            let nested: Box<Wrapper<Wrapper<dyn Debug>>> = Box::new(Wrapper { before: 2, value: Wrapper { before: 3, value: Dog(n) } });
            format!("{} {} {:?} {}", dynamic.before, dynamic.value.speak(), &nested.value.value, nested.value.before)
        }
        10 => {
            let cell: &Cell<[i32; 3]> = &Cell::new([n as i32, 2, 3]);
            let slice_cell: &Cell<[i32]> = cell;
            let cells: &[Cell<i32>] = slice_cell.as_slice_of_cells();
            cells[1].set(20);
            format!("{:?}", cell.get())
        }
        11 => {
            let mut array = [n, 5, 1];
            let slice: &mut [u8] = &mut array;
            slice.sort();
            let text: Box<str> = String::from("boxed text").into_boxed_str();
            let shared: Rc<str> = Rc::from(&*text);
            let debug: Box<dyn Debug> = Box::new(shared.clone());
            format!("{slice:?} {text} {shared} {debug:?}")
        }
        12 => {
            let closures: [Rc<dyn Fn(u8) -> u8>; 3] = [Rc::new(|v| v + 1), Rc::new(move |v| v * n), Rc::new(u8::reverse_bits)];
            closures.iter().map(|f| f(3).to_string()).collect::<Vec<_>>().join(",")
        }
        13 => {
            let callbacks: Vec<Arc<dyn Fn(&str) -> String + Send + Sync>> = vec![Arc::new(str::to_uppercase), Arc::new(move |t| t.repeat(n as usize))];
            callbacks.iter().map(|f| f("ab")).collect::<Vec<_>>().join(",")
        }
        14 => {
            let cell: Rc<RefCell<dyn FnMut() -> u8>> = {
                let mut count = n;
                Rc::new(RefCell::new(move || {
                    count += 1;
                    count
                }))
            };
            let again = Rc::clone(&cell);
            (cell.borrow_mut())();
            let second = (again.borrow_mut())();
            second.to_string()
        }
        15 => {
            let once: Rc<RefCell<Option<Box<dyn FnOnce() -> String>>>> = Rc::new(RefCell::new(Some(Box::new(move || format!("once{n}")))));
            let first = once.borrow_mut().take().map(|f| f());
            let second = once.borrow_mut().take().map(|f| f());
            format!("{first:?} {second:?}")
        }
        16 => {
            let dog = Dog(n);
            let reference: &dyn Speak = &dog;
            let double: &&dyn Speak = &reference;
            let boxed_ref: Box<&dyn Speak> = Box::new(reference);
            let rc_box: Rc<Box<dyn Speak>> = Rc::new(Box::new(Dog(n + 1)));
            format!("{} {} {}", double.speak(), boxed_ref.speak(), rc_box.speak())
        }
        17 => {
            let raw: *mut dyn Speak = Box::into_raw(Box::new(Dog(n)) as Box<dyn Speak>);
            let thin = raw as *mut Dog;
            let again: *mut dyn Speak = thin;
            unsafe {
                (*again).louder();
                let text = (*raw).speak();
                drop(Box::from_raw(again));
                text
            }
        }
        18 => {
            let from_vec: Rc<[Dog]> = vec![Dog(n), Dog(2)].into();
            let from_box: Arc<dyn Speak> = Arc::from(Box::new(Dog(n)) as Box<dyn Speak>);
            let from_string: Arc<str> = String::from("arc text").into();
            let from_iter: Rc<[u8]> = (0..n).collect();
            format!("{} {} {from_string} {from_iter:?}", from_vec.iter().map(|d| d.0 as u32).sum::<u32>(), from_box.speak())
        }
        19 => {
            let mut boxed: Box<dyn Speak> = Box::new(Dog(n));
            boxed.louder();
            let rc: Rc<dyn Speak> = boxed.into();
            let size = std::mem::size_of_val(&*rc);
            format!("{} {size}", rc.speak())
        }
        20 => {
            let mutex: Mutex<[u8; 3]> = Mutex::new([n, 2, 3]);
            let unsized_mutex: &Mutex<[u8]> = &mutex;
            unsized_mutex.lock().unwrap()[0] += 10;
            let cell: RefCell<[u8; 2]> = RefCell::new([n, 1]);
            let unsized_cell: &RefCell<[u8]> = &cell;
            unsized_cell.borrow_mut().reverse();
            format!("{:?} {:?}", mutex.lock().unwrap(), cell.borrow())
        }
        _ => String::new(),
    }
}
