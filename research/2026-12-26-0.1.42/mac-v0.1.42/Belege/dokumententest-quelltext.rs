fn documents_and_installer_stay_in_step() {
    for name in Document::NAMES {
        let original = Document::read(name).shape();
        for language in Document::LANGUAGES {
            let path = format!("docs/{language}/{name}");
            let translated = Document::read(&path).shape();
            assert_eq!(
                translated.0, original.0,
                "{path}: code blocks differ from {name}"
            );
            assert_eq!(
                translated.1, original.1,
                "{path}: headings differ from {name}"
            );
            assert_eq!(
                translated.2, original.2,
                "{path}: table rows differ from {name}"
            );
        }
    }
    let translated = Document::LANGUAGES.iter().flat_map(|language| {
        Document::NAMES
            .iter()
            .map(move |name| format!("docs/{language}/{name}"))
    });
    let written = Document::NAMES
        .iter()
        .map(|name| name.to_string())
        .chain([String::from("CONTRIBUTING.md")])
        .chain(translated);
    for path in written {
        let text = Document::read(&path).0;
        let left = text
            .split("{{")
            .skip(1)
            .any(|rest| rest.starts_with(|first: char| first.is_ascii_uppercase()));
        assert!(
            !left,
            "{path}: a placeholder for a number was left in the text"
        );
        let between: Vec<&str> = text.split('@').collect();
        let marked = between.iter().skip(1).rev().skip(1).any(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|letter| letter.is_ascii_uppercase() || letter == '_')
        });
        assert!(!marked, "{path}: a placeholder was left in the text");
    }
    let version = env!("CARGO_PKG_VERSION");
    let pinned = Document::read("rust-toolchain.toml").0;
    let channel = pinned
        .lines()
        .find_map(|line| line.strip_prefix("channel = "))
        .expect("channel in rust-toolchain.toml");
    let installer = Document::read("install.sh").0;
    assert!(
        installer.contains(&format!("version=\"{version}\"")),
        "install.sh names another version"
    );
    assert!(
        installer.contains(&format!("toolchain={channel}")),
        "install.sh names another toolchain"
    );
    let readme = Document::read("README.md").0;
    assert!(
        readme.contains(&format!("rusterpret@{version}")),
        "README.md names another version"
    );
    assert!(
        readme.contains(channel.trim_matches('"')),
        "README.md names another toolchain"
    );
}
