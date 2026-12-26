#[path = "../index.rs"]
mod page;

fn main() {
    let result = page::run();
    println!("{result}");
    if result != "openpty=0, distinct_valid_fds=true, close_slave=0, close_master=0" {
        std::process::exit(1);
    }
}
