#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Open,
    Done,
}

impl Status {
    pub fn parse(word: &str) -> Option<Status> {
        match word {
            "offen" => Some(Status::Open),
            "erledigt" => Some(Status::Done),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Status::Open => "offen",
            Status::Done => "erledigt",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub id: &'static str,
    pub title: &'static str,
    pub status: Status,
}

pub fn all() -> Vec<Record> {
    vec![
        Record {
            id: "A-101",
            title: "Angebot prüfen",
            status: Status::Open,
        },
        Record {
            id: "A-102",
            title: "Rechnung senden",
            status: Status::Done,
        },
        Record {
            id: "A-103",
            title: "Termin bestätigen",
            status: Status::Open,
        },
    ]
}

pub fn with_status(records: Vec<Record>, status: Status) -> Vec<Record> {
    records
        .into_iter()
        .filter(|record| record.status == status)
        .collect()
}
