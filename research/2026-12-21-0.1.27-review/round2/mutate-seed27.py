import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "M1": ('.filter(|(seal, _)| *seal == claim && claim.length > 0)', '.filter(|(_, _)| claim.length > 0)'),
        "M2": ('        self.seeds.get(&worker).cloned()\n', '        self.seeds.values().next().cloned()\n'),
        "M3": ('if length > stocked || Seal::of(&program.functions[..length]) != claim {', 'if length > stocked {'),
        "M4": ('&& (turned || job.base == stock.seal)', '&& (turned || job.base.length > 0)'),
        "M5": ('                Some(value) => command.env(hook, value),\n                None => command.env_remove(hook),', '                Some(value) => command.env(hook, value),\n                None => &mut command,'),
        "M6": ('            if name.starts_with(Self::RESERVED) {', '            if name.starts_with(Self::RESERVED) && false {'),
        "O1-prefix-left-out": ('                    true => &held.functions,', '                    true if false => &held.functions,\n                    true => &[],'),
        "O2-kept-without-prefix": ('                let mut more = prefix.to_vec();', '                let mut more: Vec<Function> = Vec::new();'),
        "O3-kept-nothing-beyond-seed": ('                let more = Arc::from(&program.functions[..stocked - length]);', '                let more: Arc<[Function]> = Arc::default();'),
        "O4-seed-of-another-seal-reused": ('                    Some((seal, functions)) if *seal == claim => Arc::clone(functions),', '                    Some((_, functions)) => Arc::clone(functions),'),
        "O5-cargo-keeps-hooks": ('            command.env(hook, std::env::var_os(hook).unwrap_or_default());', '            let _ = hook;'),
        "O6-empty-counts": ('        std::env::var_os(name).filter(|value| !value.is_empty())', '        std::env::var_os(name)'),
    }

    def __init__(self, tree, original):
        self.tree, self.original = Path(tree), Path(original)

    def apply(self, name):
        text = self.original.read_text()
        old, new = self.ALL[name]
        if text.count(old) != 1:
            raise SystemExit(f"{name}: found {text.count(old)} times")
        (self.tree / "src/main.rs").write_text(text.replace(old, new))
        done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(done.stderr[-2500:])
        line = [line for line in done.stderr.splitlines() if "Executable tests/acceptance.rs" in line][0]
        return self.tree / line.split("(")[1].rstrip(")")


if __name__ == "__main__":
    mutation = Mutation(sys.argv[1], sys.argv[2])
    if sys.argv[3] == "restore":
        (mutation.tree / "src/main.rs").write_text(mutation.original.read_text())
    else:
        print(mutation.apply(sys.argv[3]))
