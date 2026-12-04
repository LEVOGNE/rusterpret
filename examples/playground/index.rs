use std::fs;
use std::io;

const KNOPF: &str = "Erledigt";

pub struct Antwort {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

struct Vorgang {
    id: &'static str,
    titel: &'static str,
}

struct Ablage;

const VORGAENGE: [Vorgang; 3] = [
    Vorgang {
        id: "A-101",
        titel: "Angebot prüfen",
    },
    Vorgang {
        id: "A-102",
        titel: "Rechnung senden",
    },
    Vorgang {
        id: "A-103",
        titel: "Termin bestätigen",
    },
];

impl Antwort {
    fn seite(status: u16, inhalt: &str) -> Antwort {
        Antwort {
            status,
            location: None,
            body: format!(
                "<!doctype html>\n<html lang=\"de\">\n<meta charset=\"utf-8\">\n<title>Vorgänge</title>\n{inhalt}</html>\n"
            ),
        }
    }

    fn fehler(status: u16, titel: &str, text: &str) -> Antwort {
        let text = text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        Antwort::seite(status, &format!("<h1>{titel}</h1>\n<p>{text}</p>\n"))
    }
}

impl Ablage {
    const ORDNER: &'static str = "daten";
    const LISTE: &'static str = "daten/erledigt.txt";

    fn erledigte() -> io::Result<Vec<String>> {
        match fs::read_to_string(Self::LISTE) {
            Ok(text) => Ok(text.lines().map(String::from).collect()),
            Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(fehler) => Err(fehler),
        }
    }

    fn erledigen(id: &str) -> io::Result<()> {
        let mut ids = Self::erledigte()?;
        if ids.iter().any(|vorhanden| vorhanden == id) {
            return Ok(());
        }
        ids.push(id.to_owned());
        fs::create_dir_all(Self::ORDNER)?;
        fs::write(Self::LISTE, ids.join("\n") + "\n")
    }
}

pub fn run() -> Antwort {
    let ids = match Ablage::erledigte() {
        Ok(ids) => ids,
        Err(fehler) => return Antwort::fehler(500, "Vorgänge nicht lesbar", &fehler.to_string()),
    };
    let mut inhalt = String::from("<h1>Vorgänge</h1>\n<ul>\n");
    for vorgang in &VORGAENGE {
        let fertig = ids.iter().any(|id| id == vorgang.id);
        inhalt.push_str(&format!(
            "  <li><strong>{}</strong> {}: {}",
            vorgang.id,
            vorgang.titel,
            if fertig { "erledigt" } else { "offen" }
        ));
        if !fertig {
            inhalt.push_str(&format!(
                "\n    <form method=\"post\"><input type=\"hidden\" name=\"id\" value=\"{}\"><button type=\"submit\">{KNOPF}</button></form>\n  ",
                vorgang.id
            ));
        }
        inhalt.push_str("</li>\n");
    }
    inhalt.push_str("</ul>\n");
    Antwort::seite(200, &inhalt)
}

pub fn post(id: &str) -> Antwort {
    if !VORGAENGE.iter().any(|vorgang| vorgang.id == id) {
        return Antwort::fehler(400, "Unbekannter Vorgang", id);
    }
    match Ablage::erledigen(id) {
        Ok(()) => Antwort {
            status: 303,
            location: Some(String::from("/")),
            body: String::new(),
        },
        Err(fehler) => Antwort::fehler(500, "Nicht gespeichert", &fehler.to_string()),
    }
}
