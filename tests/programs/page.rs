const TITLE: &str = "Rusterpret";

fn heading(text: &str) -> String {
    format!("<h1>{text}</h1>")
}

fn label(x: i32) -> &'static str {
    if x < 0 {
        "negative"
    } else if x == 0 {
        "zero"
    } else {
        "positive"
    }
}

fn shout(text: &String) -> String {
    let mut loud = text.clone();
    loud.push_str("!");
    loud
}

fn repeat(word: &str, times: i32) -> String {
    let mut text = String::new();
    let mut count = 0;
    while count < times {
        if count > 0 {
            text.push_str(", ");
        }
        text = text + word;
        count = count + 1;
    }
    text
}

fn pair(x: i32) -> (i32, String) {
    (x * 3, x.to_string())
}

fn same(left: &str, right: &str) -> bool {
    left == right
}

pub fn run(x: i32) -> String {
    let mut page = heading(TITLE);
    let kind = label(x);
    page.push_str(&format!("<p>{x} is {kind}</p>"));
    let doubled = x * 2;
    page = page + &format!("<p>{} times 2 is {}</p>", x, doubled);
    page.push_str(&format!("<p>{1} before {0}, {1} again</p>", x, doubled));
    let word = String::from("echo");
    page.push_str(&shout(&word));
    let times = if x > 0 { 3 } else { 1 };
    page.push_str(&repeat(word.as_str(), times));
    let (tripled, digits) = pair(x);
    let reference = &tripled;
    page.push_str(&format!("<p>{} has {}</p>", *reference, digits));
    let flag = x > 10;
    page.push_str(&flag.to_string());
    page.push_str(&format!("{{braces}} {flag} {}", "inline"));
    if same(kind, "zero") {
        page.push_str("<p>nothing</p>");
    }
    if word != "echo" {
        page.push_str("never");
    }
    let owned = "ä ö ü – 🦀".to_owned();
    page.push_str(&owned);
    page.push_str("<p>A long piece of literal text that is longer than one hundred and twenty-seven bytes, so the template stores its length in two bytes.</p>");
    page
}
