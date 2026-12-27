use smallvec::SmallVec;

fn main() {
    let mut values = SmallVec::<[i32; 4]>::new();
    values.push(40);
    values.push(2);
    println!("{}", values.iter().sum::<i32>());
}
