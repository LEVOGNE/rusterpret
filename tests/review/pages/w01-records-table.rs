use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt::{self, Display, Write};

#[derive(Debug, Clone, PartialEq)]
enum Department {
    Engineering,
    Sales,
    Support,
    Management,
}
impl Display for Department {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Department::Engineering => "Engineering",
            Department::Sales => "Sales",
            Department::Support => "Support",
            Department::Management => "Management",
        };
        f.pad(name)
    }
}
#[derive(Debug, Clone)]
struct Employee {
    id: u32,
    name: String,
    department: Department,
    city: &'static str,
    salary_cents: i64,
    start_year: u16,
    active: bool,
    tags: Vec<&'static str>,
}
#[derive(Clone, Copy)]
enum SortKey {
    Name,
    Salary,
    Year,
    City,
}
struct Query {
    department: Option<Department>,
    min_salary: Option<i64>,
    text: Option<String>,
    only_active: bool,
    sort: Vec<(SortKey, bool)>,
    page: usize,
    per_page: usize,
}
struct Html;
impl Html {
    fn escape(text: &str) -> String {
        let mut out = String::with_capacity(text.len() + 8);
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&#39;"),
                other => out.push(other),
            }
        }
        out
    }
    fn money(cents: i64) -> String {
        let whole = (cents / 100).abs().to_string();
        let mut grouped = String::new();
        for (i, digit) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 {
                grouped.push('.');
            }
            grouped.push(digit);
        }
        format!("{}{},{:02} €", if cents < 0 { "-" } else { "" }, grouped, (cents % 100).abs())
    }
}
struct Table {
    rows: Vec<Employee>,
}
impl Table {
    fn sample(seed: u32) -> Table {
        let first = ["Ada", "Björn", "Chloé", "Dmitri", "Élodie", "Fatima", "Günther", "Hiroshi", "Ingrid", "João", "Katarzyna", "Liam", "Müller & Söhne", "Núria", "O'Brien", "Paweł"];
        let last = ["Lovelace", "Ångström", "Dupont", "Ivanov", "Lefèvre", "al-Sayed", "Größe", "Tanaka", "Bergman", "Silva", "Wiśniewska", "<script>", "Ünal", "Vila", "Ó Súilleabháin", "Żak"];
        let cities = ["Berlin", "München", "Zürich", "Wien", "Köln", "Hamburg"];
        let departments = [Department::Engineering, Department::Sales, Department::Support, Department::Management];
        let tags = ["remote", "lead", "part-time", "on-call", "new"];
        let mut state = seed.wrapping_mul(2654435761).wrapping_add(97);
        let mut next = move || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as usize
        };
        let rows = (0..60)
            .map(|i| {
                let a = next();
                Employee {
                    id: 1000 + i,
                    name: format!("{} {}", first[a % first.len()], last[next() % last.len()]),
                    department: departments[next() % 4].clone(),
                    city: cities[next() % cities.len()],
                    salary_cents: 250_000 + (next() % 900_000) as i64,
                    start_year: 1998 + (next() % 27) as u16,
                    active: next() % 5 != 0,
                    tags: tags.iter().copied().filter(|_| next() % 3 == 0).collect(),
                }
            })
            .collect();
        Table { rows }
    }
    fn select(&self, query: &Query) -> Vec<&Employee> {
        let needle = query.text.as_ref().map(|t| t.to_lowercase());
        let mut found: Vec<&Employee> = self
            .rows
            .iter()
            .filter(|e| query.department.as_ref().is_none_or(|d| *d == e.department))
            .filter(|e| query.min_salary.is_none_or(|m| e.salary_cents >= m))
            .filter(|e| !query.only_active || e.active)
            .filter(|e| needle.as_ref().is_none_or(|n| e.name.to_lowercase().contains(n.as_str()) || e.city.to_lowercase().contains(n.as_str())))
            .collect();
        found.sort_by(|a, b| {
            query
                .sort
                .iter()
                .map(|(key, descending)| {
                    let order = match key {
                        SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                        SortKey::Salary => a.salary_cents.cmp(&b.salary_cents),
                        SortKey::Year => a.start_year.cmp(&b.start_year),
                        SortKey::City => a.city.cmp(b.city),
                    };
                    if *descending { order.reverse() } else { order }
                })
                .find(|order| *order != Ordering::Equal)
                .unwrap_or_else(|| a.id.cmp(&b.id))
        });
        found
    }
    fn render(&self, query: &Query) -> String {
        let found = self.select(query);
        let pages = found.len().div_ceil(query.per_page).max(1);
        let page = query.page.min(pages - 1);
        let mut html = String::new();
        writeln!(html, "<table class=\"records\" data-total=\"{}\">", found.len()).unwrap();
        html.push_str("<thead><tr><th>#</th><th>Name</th><th>Department</th><th>City</th><th>Salary</th><th>Since</th><th>Tags</th></tr></thead>\n<tbody>\n");
        for (position, employee) in found.iter().enumerate().skip(page * query.per_page).take(query.per_page) {
            let class = if employee.active { "active" } else { "inactive" };
            let tags: Vec<String> = employee.tags.iter().map(|t| format!("<span class=\"tag\">{}</span>", Html::escape(t))).collect();
            writeln!(
                html,
                "<tr class=\"{class}\"><td>{}</td><td>{}</td><td>{:<12}</td><td>{}</td><td class=\"num\">{:>14}</td><td>{}</td><td>{}</td></tr>",
                position + 1,
                Html::escape(&employee.name),
                employee.department,
                Html::escape(employee.city),
                Html::money(employee.salary_cents),
                employee.start_year,
                tags.join(" ")
            )
            .unwrap();
        }
        html.push_str("</tbody>\n<tfoot>");
        let mut by_department: BTreeMap<String, (usize, i64)> = BTreeMap::new();
        for employee in &found {
            let entry = by_department.entry(employee.department.to_string()).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += employee.salary_cents;
        }
        for (department, (count, total)) in &by_department {
            write!(html, "<tr><td colspan=\"4\">{department} ({count})</td><td>{}</td><td colspan=\"2\">avg {}</td></tr>", Html::money(*total), Html::money(total / *count as i64)).unwrap();
        }
        let _ = write!(html, "</tfoot>\n</table>\n<nav>page {} of {pages}</nav>", page + 1);
        html
    }
}

pub fn run(x: i32) -> String {
    let table = Table::sample(x.unsigned_abs() / 8);
    let query = match x.rem_euclid(8) {
        0 => Query { department: None, min_salary: None, text: None, only_active: false, sort: vec![(SortKey::Name, false)], page: 0, per_page: 100 },
        1 => Query { department: Some(Department::Engineering), min_salary: None, text: None, only_active: true, sort: vec![(SortKey::Salary, true)], page: 0, per_page: 10 },
        2 => Query { department: None, min_salary: Some(600_000), text: None, only_active: false, sort: vec![(SortKey::City, false), (SortKey::Year, true), (SortKey::Name, false)], page: 1, per_page: 7 },
        3 => Query { department: None, min_salary: None, text: Some("ü".to_string()), only_active: false, sort: vec![(SortKey::Year, false)], page: 0, per_page: 50 },
        4 => Query { department: Some(Department::Sales), min_salary: Some(300_000), text: Some("BER".to_string()), only_active: false, sort: vec![], page: 0, per_page: 50 },
        5 => Query { department: None, min_salary: None, text: Some("<script>".to_string()), only_active: false, sort: vec![(SortKey::Name, true)], page: 0, per_page: 50 },
        6 => Query { department: Some(Department::Management), min_salary: Some(99_999_999), text: None, only_active: true, sort: vec![(SortKey::Salary, false)], page: 3, per_page: 5 },
        _ => Query { department: None, min_salary: None, text: Some("an".to_string()), only_active: true, sort: vec![(SortKey::City, true), (SortKey::Salary, true)], page: 2, per_page: 4 },
    };
    table.render(&query)
}
