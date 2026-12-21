import sys
from pathlib import Path
p = Path("src/main.rs"); s = p.read_text()
M = {
 "M1": ('.filter(|(seal, _)| *seal == claim && claim.length > 0)', '.filter(|(_, _)| claim.length > 0)'),
 "M2": ('        self.seeds.get(&worker).cloned()\n', '        self.seeds.values().next().cloned()\n'),
 "M3": ('if length > stocked || Seal::of(&program.functions[..length]) != claim {', 'if length > stocked {'),
 "M4": ('&& (turned || job.base == stock.seal)', '&& (turned || job.base.length > 0)'),
 "M5": ('                Some(value) => command.env(hook, value),\n                None => command.env_remove(hook),', '                Some(value) => command.env(hook, value),\n                None => &mut command,'),
}
a, b = M[sys.argv[1]]
assert s.count(a) == 1, sys.argv[1]
p.write_text(s.replace(a, b))
