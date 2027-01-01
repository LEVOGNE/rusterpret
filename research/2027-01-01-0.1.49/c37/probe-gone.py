import sys


class Probe:
    OLD = """        let deadline = Instant::now() + Self::PATIENCE;
        loop {
            let left = self.left();
            if left.is_empty() || Instant::now() > deadline {
                return left;
            }
"""
    NEW = """        let began = Instant::now();
        let deadline = began + Self::PATIENCE;
        let mut seen = 0;
        loop {
            let left = self.left();
            seen = seen.max(left.len());
            if left.is_empty() || Instant::now() > deadline {
                eprintln!("PROBE {}: {} left after {:?}, at most {seen} seen", thread::current().name().unwrap_or_default(), left.len(), began.elapsed());
                return left;
            }
"""

    def __init__(self, path):
        self.path = path

    def apply(self):
        text = open(self.path).read()
        assert text.count(self.OLD) == 1, text.count(self.OLD)
        open(self.path, "w").write(text.replace(self.OLD, self.NEW))


Probe(sys.argv[1]).apply()
