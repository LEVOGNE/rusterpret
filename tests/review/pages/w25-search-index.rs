use std::collections::{BTreeMap, BTreeSet, HashSet};

struct Document {
    id: usize,
    title: &'static str,
    body: &'static str,
}
struct Index {
    documents: Vec<Document>,
    postings: BTreeMap<String, BTreeMap<usize, Vec<usize>>>,
    lengths: Vec<usize>,
    stop_words: HashSet<&'static str>,
}
#[derive(Debug, PartialEq)]
enum Query {
    Term(String),
    Phrase(Vec<String>),
    Prefix(String),
    And(Box<Query>, Box<Query>),
    Or(Box<Query>, Box<Query>),
    Not(Box<Query>),
}
impl Index {
    fn normalise(word: &str) -> String {
        let lowered: String = word.chars().flat_map(char::to_lowercase).filter(|c| c.is_alphanumeric()).collect();
        let folded = lowered.replace('ä', "ae").replace('ö', "oe").replace('ü', "ue").replace('ß', "ss");
        for suffix in ["ungen", "ung", "en", "er", "es", "e", "s", "n"] {
            if let Some(stem) = folded.strip_suffix(suffix) {
                if stem.chars().count() >= 4 {
                    return stem.to_string();
                }
            }
        }
        folded
    }
    fn tokens(text: &str) -> impl Iterator<Item = String> + '_ {
        text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(Self::normalise)
    }
    fn build(documents: Vec<Document>) -> Index {
        let stop_words: HashSet<&str> = ["der", "die", "das", "und", "ist", "in", "ein", "eine", "mit", "von", "zu", "auf", "fuer", "den", "im"].into_iter().collect();
        let mut postings: BTreeMap<String, BTreeMap<usize, Vec<usize>>> = BTreeMap::new();
        let mut lengths = Vec::new();
        for document in &documents {
            let mut count = 0;
            for (position, token) in Self::tokens(document.title).chain(Self::tokens(document.body)).enumerate() {
                count += 1;
                if !stop_words.contains(token.as_str()) {
                    postings.entry(token).or_default().entry(document.id).or_default().push(position);
                }
            }
            lengths.push(count);
        }
        Index { documents, postings, lengths, stop_words }
    }
    fn parse(text: &str) -> Option<Query> {
        let mut result: Option<Query> = None;
        let mut pending_or = false;
        let mut rest = text.trim();
        while !rest.is_empty() {
            let (piece, tail) = if let Some(quoted) = rest.strip_prefix('"') {
                let end = quoted.find('"').unwrap_or(quoted.len());
                (Query::Phrase(Self::tokens(&quoted[..end]).collect()), quoted.get(end + 1..).unwrap_or(""))
            } else {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                let (word, tail) = rest.split_at(end);
                if word.eq_ignore_ascii_case("or") {
                    pending_or = true;
                    rest = tail.trim_start();
                    continue;
                }
                let query = if let Some(negated) = word.strip_prefix('-') {
                    Query::Not(Box::new(Query::Term(Self::normalise(negated))))
                } else if let Some(prefix) = word.strip_suffix('*') {
                    Query::Prefix(prefix.to_lowercase())
                } else {
                    Query::Term(Self::normalise(word))
                };
                (query, tail)
            };
            result = Some(match (result, pending_or) {
                (None, _) => piece,
                (Some(left), true) => Query::Or(Box::new(left), Box::new(piece)),
                (Some(left), false) => Query::And(Box::new(left), Box::new(piece)),
            });
            pending_or = false;
            rest = tail.trim_start();
        }
        result
    }
    fn matching(&self, query: &Query) -> BTreeSet<usize> {
        match query {
            Query::Term(term) => self.postings.get(term).map(|p| p.keys().copied().collect()).unwrap_or_default(),
            Query::Prefix(prefix) => self.postings.range(prefix.clone()..).take_while(|(term, _)| term.starts_with(prefix.as_str())).flat_map(|(_, p)| p.keys().copied()).collect(),
            Query::Phrase(words) => {
                let lists: Vec<Option<&BTreeMap<usize, Vec<usize>>>> = words.iter().filter(|w| !self.stop_words.contains(w.as_str())).map(|w| self.postings.get(w)).collect();
                let Some(Some(first)) = lists.first() else { return BTreeSet::new() };
                first
                    .iter()
                    .filter(|(id, positions)| positions.iter().any(|start| lists.iter().enumerate().skip(1).all(|(offset, list)| list.and_then(|l| l.get(*id)).is_some_and(|p| p.iter().any(|at| *at > *start && *at <= start + offset + 2)))))
                    .map(|(id, _)| *id)
                    .collect()
            }
            Query::And(a, b) => match (&**a, &**b) {
                (left, Query::Not(negated)) => &self.matching(left) - &self.matching(negated),
                (left, right) => &self.matching(left) & &self.matching(right),
            },
            Query::Or(a, b) => &self.matching(a) | &self.matching(b),
            Query::Not(inner) => &(0..self.documents.len()).collect::<BTreeSet<_>>() - &self.matching(inner),
        }
    }
    fn terms<'a>(query: &'a Query, out: &mut Vec<&'a str>) {
        match query {
            Query::Term(term) | Query::Prefix(term) => out.push(term),
            Query::Phrase(words) => out.extend(words.iter().map(String::as_str)),
            Query::And(a, b) | Query::Or(a, b) => {
                Self::terms(a, out);
                Self::terms(b, out);
            }
            Query::Not(_) => {}
        }
    }
    fn score(&self, id: usize, terms: &[&str]) -> f64 {
        let average = self.lengths.iter().sum::<usize>() as f64 / self.lengths.len().max(1) as f64;
        terms
            .iter()
            .map(|term| {
                let matching: Vec<&BTreeMap<usize, Vec<usize>>> = self.postings.range(term.to_string()..).take_while(|(t, _)| t.starts_with(term)).map(|(_, p)| p).collect();
                let frequency = matching.iter().filter_map(|p| p.get(&id)).map(Vec::len).sum::<usize>() as f64;
                let containing = matching.iter().flat_map(|p| p.keys()).collect::<BTreeSet<_>>().len() as f64;
                let idf = ((self.documents.len() as f64 - containing + 0.5) / (containing + 0.5) + 1.0).ln();
                idf * frequency * 2.2 / (frequency + 1.2 * (0.25 + 0.75 * self.lengths[id] as f64 / average))
            })
            .sum()
    }
    fn snippet(&self, id: usize, terms: &[&str]) -> String {
        let body = self.documents[id].body;
        let words: Vec<&str> = body.split_whitespace().collect();
        let hit = words.iter().position(|w| terms.iter().any(|t| Self::normalise(w).starts_with(t))).unwrap_or(0);
        let from = hit.saturating_sub(4);
        let shown: Vec<String> = words[from..(hit + 8).min(words.len())].iter().map(|w| if terms.iter().any(|t| Self::normalise(w).starts_with(t)) { format!("<mark>{w}</mark>") } else { w.to_string() }).collect();
        format!("{}{}{}", if from > 0 { "… " } else { "" }, shown.join(" "), if hit + 8 < words.len() { " …" } else { "" })
    }
    fn search(&self, text: &str) -> String {
        let Some(query) = Self::parse(text) else { return format!("{text:?}: empty query") };
        let mut terms = Vec::new();
        Self::terms(&query, &mut terms);
        let mut ranked: Vec<(f64, usize)> = self.matching(&query).into_iter().map(|id| (self.score(id, &terms), id)).collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let lines: Vec<String> = ranked.iter().map(|(score, id)| format!("  {score:>7.4} #{id} {} — {}", self.documents[*id].title, self.snippet(*id, &terms))).collect();
        format!("{text:?} -> {query:?}\n{}", if lines.is_empty() { "  no results".to_string() } else { lines.join("\n") })
    }
}

pub fn run(x: i32) -> String {
    let texts = [
        ("Füllfederhalter richtig pflegen", "Ein Füllfederhalter braucht regelmäßige Reinigung. Die Feder wird mit lauwarmem Wasser gespült, die Tinte sollte alle zwei Monate gewechselt werden."),
        ("Tinten im Vergleich", "Königsblaue Tinte ist löschbar, schwarze Tinte dokumentenecht. Tinten mit Eisengallus greifen die Feder an und brauchen häufige Reinigungen."),
        ("Notizbücher für unterwegs", "Ein gutes Notizbuch hat festes Papier, auf dem Tinte nicht durchschlägt. Größe A5 passt in jede Tasche."),
        ("Die Geschichte der Feder", "Von der Gänsefeder über die Stahlfeder zur Goldfeder: die Feder ist das Herz des Füllfederhalters und bestimmt das Schriftbild."),
        ("Papier und Größen", "DIN A4, A5 und A6 sind die üblichen Größen. Das Gewicht des Papiers wird in Gramm pro Quadratmeter angegeben."),
        ("Schönschrift lernen", "Mit einer breiten Feder und etwas Übung gelingt die Schönschrift. Übungen für jeden Tag und das richtige Papier helfen dabei."),
    ];
    let index = Index::build(texts.iter().enumerate().map(|(id, (title, body))| Document { id, title, body }).collect());
    let queries = ["feder", "Tinte Feder", "tinte or papier", "feder -tinte", "\"breiten Feder\"", "\"die Feder\"", "größe*", "reinig*", "papier größen a5", "FÜLLFEDERHALTER", "nichts", "", "-feder", "tint* or schön* -gold", "\"regelmäßige Reinigung\" or \"Gramm pro Quadratmeter\"", "übung"];
    match x.rem_euclid(3) {
        0 => queries.iter().map(|q| index.search(q)).collect::<Vec<_>>().join("\n"),
        1 => index.postings.iter().map(|(term, postings)| format!("{term}:{}", postings.iter().map(|(id, positions)| format!("{id}×{}", positions.len())).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(" "),
        _ => index.search(queries[(x / 3).rem_euclid(queries.len() as i32) as usize]),
    }
}
