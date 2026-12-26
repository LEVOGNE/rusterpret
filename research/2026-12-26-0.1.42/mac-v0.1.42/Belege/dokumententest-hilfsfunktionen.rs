struct Document(String);

impl Document {
    const NAMES: [&'static str; 3] = ["README.md", "CHANGELOG.md", "BENCHMARKS.md"];
    const LANGUAGES: [&'static str; 5] = ["de", "es", "fr", "tr", "ar"];

    fn read(path: &str) -> Document {
        let location = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
        Document(fs::read_to_string(location).unwrap_or_else(|error| panic!("{path}: {error}")))
    }

    fn shape(&self) -> (Vec<String>, [usize; 3], usize) {
        let mut blocks = Vec::new();
        let mut block: Option<String> = None;
        let mut headings = [0; 3];
        let mut rows = 0;
        for line in self.0.lines() {
            let fence = line.trim_start().starts_with("```");
            match (block.take(), fence) {
                (Some(text), true) => blocks.push(text),
                (Some(text), false) => block = Some(format!("{text}{line}\n")),
                (None, true) => block = Some(format!("{line}\n")),
                (None, false) => {
                    let level = line
                        .chars()
                        .take_while(|character| *character == '#')
                        .count();
                    if (1..=3).contains(&level) && line[level..].starts_with(' ') {
                        headings[level - 1] += 1;
                    }
                    rows += usize::from(line.starts_with('|'));
                }
            }
        }
        (blocks, headings, rows)
    }
}
