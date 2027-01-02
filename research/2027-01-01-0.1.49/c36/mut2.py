import sys
class Mutation:
    KINDS = {
        'link': ('''                if !fs::symlink_metadata(kept).is_ok_and(|found| found.is_dir()) {
                    continue;
                }
''', ''),
        'every': ('''        let mut claimed = self.claimed.lock().unwrap_or_else(PoisonError::into_inner);
        if claimed.contains_key(folder) {
            return Ok(());
        }
''', '''        let mut claimed = self.claimed.lock().unwrap_or_else(PoisonError::into_inner);
        if claimed.contains_key(folder) {
            let gone = format!("{}-", std::process::id());
            for run in fs::read_dir(folder.with_file_name(Self::COPIES)).into_iter().flatten().flatten() {
                if run.file_name().to_str().is_some_and(|name| name.starts_with(&gone)) {
                    let _ = fs::remove_dir_all(run.path());
                }
            }
            return Ok(());
        }
'''),
        'paths': ('''.and_then(|rest| rest.strip_suffix(Self::PATHS))''', '''.and_then(|rest| rest.strip_suffix("-never"))'''),
    }
    def __init__(self, path, kind):
        self.path, (self.old, self.new) = path, self.KINDS[kind]
    def apply(self):
        text = open(self.path).read()
        assert text.count(self.old) == 1, text.count(self.old)
        open(self.path, 'w').write(text.replace(self.old, self.new))
Mutation(sys.argv[1], sys.argv[2]).apply()
