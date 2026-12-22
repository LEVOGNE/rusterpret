pub struct Kept;
pub fn run(x:i32)->String {
 let name=std::any::type_name::<Kept>();
 if x==1 { panic!("{} gave up",name); }
 format!("{} {} {:?}",name,module_path!(),std::any::type_name::<Option<Kept>>())
}
fn main(){println!("{}",run(std::env::args().nth(1).unwrap().parse().unwrap()));}
