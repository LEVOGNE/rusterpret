pub struct Token(pub i32);

pub fn read(token: Token) -> i32 {
    token.0
}

pub fn level() -> i32 {
    let unused = 1;
    if cfg!(fast) {
        100
    } else if cfg!(feature = "loud") {
        10
    } else {
        1
    }
}
