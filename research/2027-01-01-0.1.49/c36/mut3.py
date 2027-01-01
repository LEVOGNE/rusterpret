import sys
class Mutation:
    KINDS = {
        'place': ('std::iter::once((place.to_path_buf(), true))\n            .chain(', 'std::iter::empty()\n            .chain('),
        'calls': ('let folders = [Self::CALLS, Self::COPIES, Self::SHARED, Self::UNTARGETED];', 'let folders = [Self::COPIES, Self::COPIES, Self::SHARED, Self::UNTARGETED];'),
        'manifests': ('let folders = [Self::CALLS, Self::COPIES, Self::SHARED, Self::UNTARGETED];', 'let folders = [Self::CALLS, Self::CALLS, Self::SHARED, Self::UNTARGETED];'),
        'shared': ('let folders = [Self::CALLS, Self::COPIES, Self::SHARED, Self::UNTARGETED];', 'let folders = [Self::CALLS, Self::COPIES, Self::CALLS, Self::UNTARGETED];'),
        'untargeted': ('let folders = [Self::CALLS, Self::COPIES, Self::SHARED, Self::UNTARGETED];', 'let folders = [Self::CALLS, Self::COPIES, Self::SHARED, Self::CALLS];'),
        'message': ('.chain([(place.join(Self::MESSAGE), false)])', '.chain([(place.join(Self::CALLS), true)])'),
        'link': ('''                if !fs::symlink_metadata(kept).is_ok_and(|found| found.is_dir()) {
                    continue;
                }
''', ''),
    }
    def __init__(self, path, kind):
        self.path, (self.old, self.new) = path, self.KINDS[kind]
    def apply(self):
        text = open(self.path).read()
        assert text.count(self.old) == 1, text.count(self.old)
        open(self.path, 'w').write(text.replace(self.old, self.new))
Mutation(sys.argv[1], sys.argv[2]).apply()
