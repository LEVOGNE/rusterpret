use std::{fs, io};

fn detail<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("Ok({value:?})"),
        Err(error) => format!(
            "Err(kind={:?}, raw_os_error={:?}, message={})",
            error.kind(), error.raw_os_error(), error
        ),
    }
}

pub fn run(op: &str, case: &str) -> String {
    if op == "copy" {
        return detail(fs::copy(format!("data/{case}/src"), format!("data/{case}/dst")));
    }
    let path = format!("data/{case}/a");
    match op {
        "read" => detail(fs::read(path)),
        "metadata" => match fs::metadata(path) {
            Ok(m) => format!("Ok(is_file={}, len={}); metadata={m:?}", m.is_file(), m.len()),
            Err(error) => detail::<fs::Metadata>(Err(error)),
        },
        "canonicalize" => detail(fs::canonicalize(path)),
        _ => unreachable!(),
    }
}
