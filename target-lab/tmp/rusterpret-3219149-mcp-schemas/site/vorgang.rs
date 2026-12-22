pub struct Antwort {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

struct Vorgang {
    id: &'static str,
    titel: &'static str,
}

const VORGANG: Vorgang = Vorgang {
    id: "A-101",
    titel: "Angebot prüfen",
};

impl Antwort {
    fn seite(status: u16, inhalt: &str) -> Antwort {
        Antwort {
            status,
            location: None,
            body: format!(
                "<!doctype html>\n<html lang=\"de\">\n<meta charset=\"utf-8\">\n<title>Vorgang</title>\n{inhalt}</html>\n"
            ),
        }
    }
}

pub fn run(erledigt: Option<&str>) -> Antwort {
    match erledigt {
        None => Antwort::seite(
            200,
            &format!(
                "<h1>Vorgang {}</h1>\n<p>{}, Status: offen</p>\n<form method=\"post\" action=\"/vorgang\">\n  <input type=\"hidden\" name=\"id\" value=\"{}\">\n  <button type=\"submit\">Erledigt</button>\n</form>\n",
                VORGANG.id, VORGANG.titel, VORGANG.id
            ),
        ),
        Some(id) if id == VORGANG.id => Antwort::seite(
            200,
            &format!(
                "<h1>Formular verarbeitet</h1>\n<p>Vorgang {} wurde als erledigt gemeldet. Diese Seite speichert nichts: Beim nächsten Aufruf ist der Vorgang wieder offen. Wie eine Seite speichert, zeigt examples/ablage.</p>\n<p><a href=\"/vorgang\">Zurück zum Vorgang</a></p>\n",
                VORGANG.id
            ),
        ),
        Some(_) => Antwort::seite(
            400,
            "<h1>Unbekannter Vorgang</h1>\n<p>Diesen Vorgang gibt es nicht.</p>\n",
        ),
    }
}

pub fn post(id: &str) -> Antwort {
    if id != VORGANG.id {
        return Antwort::seite(
            400,
            "<h1>Ungültige Vorgangs-ID</h1>\n<p>Das Formular nennt keinen bekannten Vorgang. Erwartet wird zum Beispiel A-101.</p>\n",
        );
    }
    Antwort {
        status: 303,
        location: Some(format!("/vorgang?erledigt={id}")),
        body: String::new(),
    }
}
