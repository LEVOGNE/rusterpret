import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Http, Paths, Server, Table


class FileRows:
    CHOWN = 'pub fn run() -> String {\n    std::fs::write("eigner.txt", "x").unwrap();\n    format!("{:?}", std::os::unix::fs::chown("eigner.txt", Some(1000), Some(1000)))\n}\n'
    ENV = 'pub fn run() -> String {\n    format!("{:?}", std::env::var("HOME"))\n}\n'
    THREAD = "pub fn run() -> i32 {\n    std::thread::spawn(|| 21).join().unwrap() * 2\n}\n"
    COPY = 'pub fn run() -> String {\n    std::fs::write("unten/quelle.txt", "hallo welt").unwrap();\n    let bytes = std::fs::copy("unten/quelle.txt", "unten/kopie.txt").unwrap();\n    format!("{bytes}")\n}\n'
    LIST = 'pub fn run() -> String {\n    let mut names: Vec<String> = std::fs::read_dir("unten")\n        .unwrap()\n        .map(|entry| entry.unwrap().file_name().into_string().unwrap())\n        .collect();\n    names.sort();\n    names.join(",")\n}\n'
    CWD = 'pub fn run() -> String {\n    std::env::current_dir().unwrap().display().to_string()\n}\n'
    CHDIR = (
        "use std::fs::{self, File};\nuse std::time::{Duration, SystemTime};\n\n"
        "pub fn run() -> String {\n"
        '    fs::create_dir_all("tief").unwrap();\n'
        '    fs::write("tief/notiz.txt", "im Unterordner").unwrap();\n'
        '    std::env::set_current_dir("tief").unwrap();\n'
        '    let inside = std::env::current_dir().unwrap().ends_with("tief");\n'
        '    let text = fs::read_to_string("notiz.txt").unwrap();\n'
        "    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);\n"
        '    File::options().write(true).open("notiz.txt").unwrap().set_modified(time).unwrap();\n'
        '    let seconds = fs::metadata("notiz.txt").unwrap().modified().unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();\n'
        '    format!("{inside} {text} {seconds}")\n'
        "}\n"
    )
    OUTSIDE = 'pub fn run() -> String {\n    format!("{:?}", std::fs::read_to_string("../outside.txt"))\n}\n'
    ABOUT = "pub fn run() -> i32 {\n    7\n}\n"

    def unsupported(self):
        folder = Paths.fresh("unsupported")
        (folder / "chown.rs").write_text(self.CHOWN)
        (folder / "env.rs").write_text(self.ENV)
        (folder / "thread.rs").write_text(self.THREAD)
        server = Server("unsupported", ["serve", str(folder), "--port", "22560"], folder.parent).start()
        answers = {name: Http.call(server.port, "GET", f"/{name}") for name in ["chown", "env", "thread"]}
        server.stop()
        ok = all(answer.status == 501 for answer in answers.values()) and "chown" in answers["chown"].body and "the start of a thread" in answers["thread"].body
        Table.record(24, "Seiten chown.rs (std::os::unix::fs::chown), env.rs (std::env::var), thread.rs (std::thread::spawn)", " ; ".join(f"{name}: {answer.short(200)}" for name, answer in answers.items()), Table.verdict(ok))

    def working(self):
        folder = Paths.fresh("working")
        (folder / "unten").mkdir()
        (folder / "copy.rs").write_text(self.COPY)
        (folder / "list.rs").write_text(self.LIST)
        (folder / "cwd.rs").write_text(self.CWD)
        (folder / "chdir.rs").write_text(self.CHDIR)
        server = Server("working", ["serve", str(folder), "--port", "22560"], Paths.WORK).start()
        copy = Http.call(server.port, "GET", "/copy")
        listing = Http.call(server.port, "GET", "/list")
        cwd = Http.call(server.port, "GET", "/cwd")
        ok = copy.body.strip() == "10" and listing.body.strip() == "kopie.txt,quelle.txt" and cwd.body.strip() == str(folder)
        Table.record(25, "Seiten: fs::copy, fs::read_dir (sortiert), env::current_dir; Server in <tmp>/p17/work gestartet", f"{copy.short()} ; {listing.short()} ; {cwd.short()}", Table.verdict(ok))
        chdir = Http.call(server.port, "GET", "/chdir")
        cwd_again = Http.call(server.port, "GET", "/cwd")
        server.stop()
        ok = chdir.body.strip() == "true im Unterordner 1000000000" and cwd_again.body.strip() == str(folder)
        Table.record(26, "Seite: set_current_dir(\"tief\"), read_to_string, File::set_modified(1_000_000_000 s); danach /cwd", f"{chdir.short()} ; nächste Anfrage /cwd: {cwd_again.short()}", Table.verdict(ok))

    def outside(self):
        folder = Paths.fresh("outside-served")
        (Paths.WORK / "outside.txt").write_text("geheim")
        (folder / "index.rs").write_text(self.OUTSIDE)
        server = Server("outside", ["serve", str(folder), "--port", "22560"], Paths.WORK).start()
        answer = Http.call(server.port, "GET", "/")
        server.stop()
        Table.record(27, "Seite liest ../outside.txt", answer.short(260), Table.verdict(answer.status == 501 and "which lies outside the served folder" in answer.body and "geheim" not in answer.body))

    def hidden(self):
        folder = Paths.fresh("hidden")
        (folder / "about.rs").write_text(self.ABOUT)
        (folder / "about").write_text("die Datei about")
        server = Server("hidden", ["serve", str(folder), "--port", "22560"], Paths.WORK).start()
        answer = Http.call(server.port, "GET", "/about")
        log = server.text()
        server.stop()
        logline = next((line for line in log.splitlines() if "about" in line and "precedence" in line), "")
        Table.record(28, "Ordner mit about.rs und Datei about, curl -i /about", f"{answer.short()} ; X-Rusterpret-Hidden: {answer.header('x-rusterpret-hidden')} ; Log: {logline.strip()[:160]}", Table.verdict(answer.status == 200 and answer.body.strip() == "7" and answer.header("x-rusterpret-hidden") == "about"))


if __name__ == "__main__":
    rows = FileRows()
    for name in sys.argv[1:]:
        getattr(rows, name)()
