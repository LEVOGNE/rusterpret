use std::sync::Mutex;

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn note(text: &str) {
    LOG.lock().unwrap().push(String::from(text));
}

pub fn taken() -> String {
    std::mem::take(&mut *LOG.lock().unwrap()).join(SEPARATOR)
}

const SEPARATOR: &str = ";";
