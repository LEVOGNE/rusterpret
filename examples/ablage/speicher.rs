use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct Speicher {
    ordner: PathBuf,
}

impl Speicher {
    const LISTE: &'static str = "erledigt.txt";
    const ENTWURF: &'static str = "erledigt.txt.neu";
    const SPERRE: &'static str = "sperre";

    pub fn in_ordner(ordner: &Path) -> Speicher {
        Speicher {
            ordner: ordner.to_path_buf(),
        }
    }

    pub fn erledigte(&self) -> io::Result<Vec<String>> {
        match fs::read_to_string(self.ordner.join(Self::LISTE)) {
            Ok(text) => Ok(text.lines().map(String::from).collect()),
            Err(fehler) if fehler.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(fehler) => Err(fehler),
        }
    }

    pub fn erledigen(&self, id: &str) -> io::Result<bool> {
        fs::create_dir_all(&self.ordner)?;
        let sperre = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.ordner.join(Self::SPERRE))?;
        sperre.lock()?;
        let mut ids = self.erledigte()?;
        if ids.iter().any(|vorhanden| vorhanden == id) {
            return Ok(false);
        }
        ids.push(id.to_owned());
        let entwurf = self.ordner.join(Self::ENTWURF);
        let mut datei = File::create(&entwurf)?;
        for vorhanden in &ids {
            writeln!(datei, "{vorhanden}")?;
        }
        datei.sync_all()?;
        fs::rename(&entwurf, self.ordner.join(Self::LISTE))?;
        File::open(&self.ordner)?.sync_all()?;
        Ok(true)
    }
}
