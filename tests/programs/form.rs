pub struct Answer {
    pub body: String,
    pub status: u16,
    pub location: Option<String>,
}

pub fn run(name: Option<&str>) -> Answer {
    Answer {
        body: format!("{name:?}"),
        status: 200,
        location: None,
    }
}

pub fn post(text: &str, more: Option<&str>, count: u8, sure: bool) -> Answer {
    let body = format!("{text:?} {more:?} {count} {sure}");
    match count {
        0 => Answer {
            body,
            status: 422,
            location: None,
        },
        7 => Answer {
            body,
            status: 299,
            location: None,
        },
        8 => Answer {
            body,
            status: 303,
            location: Some(String::from("//elsewhere.example/")),
        },
        9 => Answer {
            body,
            status: 303,
            location: None,
        },
        _ => Answer {
            body,
            status: 201,
            location: Some(format!("/form?name={count}")),
        },
    }
}
