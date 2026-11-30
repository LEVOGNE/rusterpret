mod speicher;

use speicher::Speicher;
use std::path::Path;

pub struct Antwort {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

struct Vorgang {
    id: &'static str,
    titel: &'static str,
}

const ORDNER: &str = ".daten";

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
}

fn sicher(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn bekannt(id: &str) -> bool {
    VORGAENGE.iter().any(|vorgang| vorgang.id == id)
}

pub fn liste(ordner: &Path, erledigt: Option<&str>) -> Antwort {
    let ids = match Speicher::in_ordner(ordner).erledigte() {
        Ok(ids) => ids,
        Err(fehler) => {
            return Antwort::seite(
                500,
                &format!(
                    "<h1>Vorgänge nicht lesbar</h1>\n<p>Der gespeicherte Stand kann nicht gelesen werden: {}</p>\n",
                    sicher(&fehler.to_string())
                ),
            );
        }
    };
    let mut inhalt = String::from("<h1>Vorgänge</h1>\n");
    match erledigt {
        None => {}
        Some(id) if ids.iter().any(|gespeichert| gespeichert == id) => {
            inhalt.push_str(&format!("<p>Gespeichert: Vorgang {id} ist erledigt.</p>\n"));
        }
        Some(id) => {
            return Antwort::seite(
                400,
                &format!(
                    "<h1>Keine Bestätigung</h1>\n<p>Für {} ist nichts gespeichert.</p>\n",
                    sicher(id)
                ),
            );
        }
    }
    inhalt.push_str("<ul>\n");
    for vorgang in &VORGAENGE {
        let fertig = ids.iter().any(|gespeichert| gespeichert == vorgang.id);
        inhalt.push_str(&format!(
            "  <li><strong>{}</strong> {}: {}",
            vorgang.id,
            vorgang.titel,
            if fertig { "erledigt" } else { "offen" }
        ));
        if !fertig {
            inhalt.push_str(&format!(
                "\n    <form method=\"post\" action=\"/vorgaenge\"><input type=\"hidden\" name=\"id\" value=\"{}\"><button type=\"submit\">Erledigt</button></form>\n  ",
                vorgang.id
            ));
        }
        inhalt.push_str("</li>\n");
    }
    inhalt.push_str("</ul>\n");
    Antwort::seite(200, &inhalt)
}

pub fn abschliessen(ordner: &Path, id: &str) -> Antwort {
    if !bekannt(id) {
        return Antwort::seite(
            400,
            &format!(
                "<h1>Unbekannter Vorgang</h1>\n<p>{} ist kein Vorgang dieser Liste.</p>\n",
                sicher(id)
            ),
        );
    }
    match Speicher::in_ordner(ordner).erledigen(id) {
        Ok(_) => Antwort {
            status: 303,
            location: Some(format!("/vorgaenge?erledigt={id}")),
            body: String::new(),
        },
        Err(fehler) => Antwort::seite(
            500,
            &format!(
                "<h1>Nicht gespeichert</h1>\n<p>Vorgang {id} wurde nicht gespeichert: {}. Der bisherige Stand ist unverändert.</p>\n<p><a href=\"/vorgaenge\">Zur Liste</a></p>\n",
                sicher(&fehler.to_string())
            ),
        ),
    }
}

pub fn run(erledigt: Option<&str>) -> Antwort {
    liste(Path::new(ORDNER), erledigt)
}

pub fn post(id: &str) -> Antwort {
    abschliessen(Path::new(ORDNER), id)
}
