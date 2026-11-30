use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

#[derive(Debug, PartialEq)]
enum CsvError {
    UnterminatedQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
    BadNumber { line: usize, column: &'static str, text: String },
}
#[derive(Debug, Clone)]
struct Sale {
    date: (u16, u8, u8),
    region: String,
    product: String,
    units: u32,
    price: f64,
    note: String,
}
struct Csv;
impl Csv {
    fn records(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
        let mut records = Vec::new();
        let mut record = Vec::new();
        let mut field = String::new();
        let mut quoted = false;
        let mut line = 1;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match (quoted, c) {
                (true, '"') if chars.peek() == Some(&'"') => {
                    field.push('"');
                    chars.next();
                }
                (true, '"') => quoted = false,
                (true, c) => {
                    line += (c == '\n') as usize;
                    field.push(c);
                }
                (false, '"') if field.is_empty() => quoted = true,
                (false, ',') | (false, ';') => record.push(std::mem::take(&mut field)),
                (false, '\r') => {}
                (false, '\n') => {
                    record.push(std::mem::take(&mut field));
                    if record.iter().any(|f| !f.is_empty()) {
                        records.push(std::mem::take(&mut record));
                    } else {
                        record.clear();
                    }
                    line += 1;
                }
                (false, c) => field.push(c),
            }
        }
        if quoted {
            return Err(CsvError::UnterminatedQuote { line });
        }
        if !field.is_empty() || !record.is_empty() {
            record.push(field);
            records.push(record);
        }
        Ok(records)
    }
    fn sales(text: &str) -> Result<Vec<Sale>, CsvError> {
        let records = Self::records(text)?;
        let header: HashMap<String, usize> = records.first().map(|h| h.iter().enumerate().map(|(i, name)| (name.trim().to_lowercase(), i)).collect()).unwrap_or_default();
        let column = |name: &str| header.get(name).copied().unwrap_or(usize::MAX);
        let mut sales = Vec::new();
        for (index, record) in records.iter().enumerate().skip(1) {
            let line = index + 1;
            if record.len() != header.len() {
                return Err(CsvError::FieldCount { line, expected: header.len(), found: record.len() });
            }
            let get = |name: &str| record.get(column(name)).map_or("", |f| f.trim());
            let mut date = get("date").splitn(3, ['-', '.', '/']).map(|p| p.parse::<u16>().unwrap_or(0));
            let date = (date.next().unwrap_or(0), date.next().unwrap_or(0) as u8, date.next().unwrap_or(0) as u8);
            let units = get("units").parse().map_err(|_| CsvError::BadNumber { line, column: "units", text: get("units").to_string() })?;
            let price = get("price").replace(',', ".").trim_end_matches(['€', ' ']).parse().map_err(|_| CsvError::BadNumber { line, column: "price", text: get("price").to_string() })?;
            sales.push(Sale { date, region: get("region").to_string(), product: get("product").to_string(), units, price, note: get("note").to_string() });
        }
        Ok(sales)
    }
    fn field(text: &str) -> String {
        if text.contains([',', '"', '\n', ';']) || text.starts_with(' ') || text.ends_with(' ') { format!("\"{}\"", text.replace('"', "\"\"")) } else { text.to_string() }
    }
}
fn report(sales: &[Sale]) -> String {
    let mut out = String::new();
    let mut by_region: BTreeMap<&str, (u32, f64)> = BTreeMap::new();
    let mut by_month: BTreeMap<(u16, u8), BTreeMap<&str, f64>> = BTreeMap::new();
    let mut by_product: HashMap<&str, Vec<&Sale>> = HashMap::new();
    for sale in sales {
        let revenue = sale.units as f64 * sale.price;
        let entry = by_region.entry(&sale.region).or_default();
        entry.0 += sale.units;
        entry.1 += revenue;
        *by_month.entry((sale.date.0, sale.date.1)).or_default().entry(&sale.product).or_default() += revenue;
        by_product.entry(&sale.product).or_default().push(sale);
    }
    let total: f64 = by_region.values().map(|(_, revenue)| revenue).sum();
    let _ = writeln!(out, "{:<12}{:>8}{:>14}{:>8}", "Region", "Units", "Revenue", "Share");
    for (region, (units, revenue)) in &by_region {
        let _ = writeln!(out, "{region:<12}{units:>8}{revenue:>14.2}{:>7.1}%", revenue / total * 100.0);
    }
    let _ = writeln!(out, "{:<12}{:>8}{total:>14.2}", "Total", by_region.values().map(|(units, _)| units).sum::<u32>());
    let products: Vec<&str> = { let mut names: Vec<&str> = by_product.keys().copied().collect(); names.sort_unstable(); names };
    let _ = writeln!(out, "\n{:<8}{}", "Month", products.iter().map(|p| format!("{p:>14.12}")).collect::<String>());
    for ((year, month), revenues) in &by_month {
        let _ = writeln!(out, "{year}-{month:02} {}", products.iter().map(|p| revenues.get(p).map_or(format!("{:>14}", "—"), |r| format!("{r:>14.2}"))).collect::<String>());
    }
    let mut ranking: Vec<(&str, f64, u32, f64)> = by_product.iter().map(|(name, list)| {
        let units: u32 = list.iter().map(|s| s.units).sum();
        let revenue: f64 = list.iter().map(|s| s.units as f64 * s.price).sum();
        (*name, revenue, units, revenue / units.max(1) as f64)
    }).collect();
    ranking.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let _ = writeln!(out);
    for (rank, (name, revenue, units, average)) in ranking.iter().enumerate() {
        let _ = writeln!(out, "{}. {name}: {revenue:.2} from {units} units (avg {average:.3})", rank + 1);
    }
    let best = sales.iter().max_by(|a, b| (a.units as f64 * a.price).total_cmp(&(b.units as f64 * b.price)));
    let noted: Vec<String> = sales.iter().filter(|s| !s.note.is_empty()).map(|s| format!("{:04}-{:02}-{:02} {:?}", s.date.0, s.date.1, s.date.2, s.note)).collect();
    let _ = writeln!(out, "\nbest sale: {:?}\nnotes: {noted:#?}", best.map(|s| (&s.product, s.units, s.price)));
    let _ = writeln!(out, "\nregion,units,revenue,comment");
    for (region, (units, revenue)) in &by_region {
        let _ = writeln!(out, "{},{units},{revenue:.2},{}", Csv::field(region), Csv::field(&format!("{region}, \"{units}\" units")));
    }
    out
}
fn sample(seed: u32, rows: usize) -> String {
    let regions = ["Nord", "Süd", "Ost", "West", "Übersee, EU"];
    let products = ["Füllfederhalter", "Notizbuch \"A5\"", "Tinte; blau", "Bleistift"];
    let notes = ["", "", "", "Rabatt 10 %", "Kunde: \"Müller & Söhne\"", "mehrzeilig\nzweite Zeile", " führendes Leerzeichen"];
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(3);
    let mut next = move |below: usize| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as usize % below
    };
    let mut text = String::from("Date,Region,Product,Units,Price,Note\r\n");
    for _ in 0..rows {
        let _ = write!(text, "2024-{:02}-{:02},{},{},{},{}.{:02},{}\r\n", 1 + next(6), 1 + next(28), Csv::field(regions[next(5)]), Csv::field(products[next(4)]), 1 + next(40), 1 + next(90), next(100), Csv::field(notes[next(7)]));
    }
    text
}

pub fn run(x: i32) -> String {
    let broken = [
        "Date,Region,Product,Units,Price,Note\n2024-01-01,Nord,Stift,3,1.50,\"offen\n",
        "Date,Region,Product,Units,Price,Note\n2024-01-01,Nord,Stift,3,1.50\n",
        "Date,Region,Product,Units,Price,Note\n2024-01-01,Nord,Stift,drei,1.50,\n",
        "Date,Region,Product,Units,Price,Note\n\n2024-01-01,Nord,Stift,3,\"1,50 €\",ok\n01.02.2024;Süd;Stift;2;abc;\n",
        "",
        "Date,Region,Product,Units,Price,Note",
    ];
    let text = match x.rem_euclid(10) {
        n @ 0..=5 => broken[n as usize].to_string(),
        6 => sample(x as u32, 10),
        7 => sample(x as u32, 200),
        8 => sample(x as u32, 2000),
        _ => sample(x as u32, 1),
    };
    match Csv::sales(&text) {
        Ok(sales) if sales.is_empty() => format!("no sales in {} bytes", text.len()),
        Ok(sales) => format!("{} sales\n{}", sales.len(), report(&sales)),
        Err(error) => format!("error: {error:?}"),
    }
}
