mod records;

use records::{Record, Status};

fn escape(text: &str) -> String {
    let mut safe = String::new();
    for character in text.chars() {
        match character {
            '&' => safe.push_str("&amp;"),
            '<' => safe.push_str("&lt;"),
            '>' => safe.push_str("&gt;"),
            '"' => safe.push_str("&quot;"),
            other => safe.push(other),
        }
    }
    safe
}

fn row(record: &Record) -> String {
    format!(
        "  <li><strong>{}</strong> {} ({})</li>\n",
        record.id,
        escape(record.title),
        record.status.word()
    )
}

pub fn run(status: &str) -> String {
    let Some(wanted) = Status::parse(status) else {
        return format!(
            "<p>Unknown status: {}. Use offen or erledigt.</p>\n",
            escape(status)
        );
    };
    let everything = records::all();
    let total = everything.len();
    let found = records::with_status(everything, wanted);
    let mut page = format!("<h1>Vorgänge: {}</h1>\n<ul>\n", wanted.word());
    for record in &found {
        page.push_str(&row(record));
    }
    page.push_str("</ul>\n");
    page.push_str(&format!("<p>{} of {}</p>\n", found.len(), total));
    page
}
