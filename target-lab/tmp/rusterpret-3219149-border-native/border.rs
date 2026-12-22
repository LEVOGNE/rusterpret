use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{symlink, DirBuilderExt, MetadataExt, PermissionsExt};

fn told<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("Ok({value:?})"),
        Err(error) => format!(
            "Err({:?}, {:?}, {error})",
            error.kind(),
            error.raw_os_error()
        ),
    }
}

fn names(path: &str) -> io::Result<Vec<String>> {
    let mut names = fs::read_dir(path)?
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<io::Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

fn sizes(path: &str) -> io::Result<Vec<(String, u64)>> {
    let mut sizes = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        sizes.push((name, entry.metadata()?.len()));
    }
    sizes.sort();
    Ok(sizes)
}

fn inner(path: io::Result<std::path::PathBuf>) -> io::Result<String> {
    let here = std::env::current_dir()?;
    let path = path?;
    Ok(match path.strip_prefix(&here) {
        Ok(inner) => inner.display().to_string(),
        Err(_) => path.display().to_string(),
    })
}

pub fn run(call: &str) -> String {
    match call {
        "lesen" => told(fs::read_to_string("tor/datei.txt")),
        "zurueck" => told(fs::read_to_string("tor/unter/../datei.txt")),
        "absolut" => told(
            std::env::current_dir().and_then(|here| fs::read_to_string(here.join("tor/datei.txt"))),
        ),
        "schreiben" => told(fs::write("tor/datei.txt", "neu")),
        "anlegen" => told(File::create_new("tor/neu.txt").map(|_| ())),
        "anhaengen" => told(
            OpenOptions::new()
                .append(true)
                .open("tor/datei.txt")
                .and_then(|mut file| file.write_all(b"+")),
        ),
        "status" => told(fs::metadata("tor/datei.txt").map(|data| (data.len(), data.mode() & 0o777))),
        "linkstatus" => told(fs::symlink_metadata("tor/verweis").map(|data| data.file_type().is_symlink())),
        "liste" => told(names("tor/unter")),
        "eintraege" => told(sizes("tor/unter")),
        "kanonisch" => told(inner(fs::canonicalize("tor/verweis"))),
        "rechte" => told(fs::set_permissions("tor/datei.txt", fs::Permissions::from_mode(0o600))),
        "verweis_lesen" => told(fs::read_link("tor/verweis")),
        "verweis_machen" => told(symlink("datei.txt", "tor/neuer-verweis")),
        "hart" => told(fs::hard_link("tor/datei.txt", "tor/hart.txt")),
        "ordner" => told(fs::create_dir("tor/neu")),
        "ordner_modus" => told(fs::DirBuilder::new().mode(0o700).create("tor/eng")),
        "ordner_weg" => told(fs::remove_dir("tor/leer")),
        "loeschen" => told(fs::remove_file("tor/datei.txt")),
        "umbenennen" => told(fs::rename("tor/datei.txt", "tor/umbenannt.txt")),
        "kopieren" => told(fs::copy("tor/datei.txt", "tor/kopie.txt")),
        "alles_weg" => told(fs::remove_dir_all("tor/unter")),
        "wechsel" => told(
            std::env::set_current_dir("tor/unter")
                .and_then(|()| fs::read_to_string("../datei.txt")),
        ),
        "zeiten" => told(
            OpenOptions::new()
                .write(true)
                .open("tor/datei.txt")
                .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
                .and_then(|()| fs::metadata("tor/datei.txt"))
                .map(|data| data.modified().ok()),
        ),
        _ => String::from("unbekannt"),
    }
}

fn main() {
    let call = std::env::args().nth(1).unwrap_or_default();
    print!("{}", run(&call));
}
