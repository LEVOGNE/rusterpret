import subprocess,sys
class Mutations:
    CASES=[
     ('cargo of a project without the limit','            .arg(Workers::asked(self.memory))\n','            .arg("")\n'),
     ('cargo of the standard library without the limit','            .arg(Workers::asked(memory))\n','            .arg("")\n'),
     ('no sentence after a failure','            Some(memory) => format!("{}\\n\\n{}\\n", report.trim_end(), Self::strain(memory)),','            Some(_) => report,'),
     ('the sentence also without the option','        match memory.filter(|_| Self::ENFORCED) {\n            Some(memory) => format!("{}\\n\\n{}\\n", report.trim_end()','        match memory.or(Some(4096)).filter(|_| Self::ENFORCED) {\n            Some(memory) => format!("{}\\n\\n{}\\n", report.trim_end()'),
     ('no field in the data','            .then(|| number.parse().ok())\n            .flatten()','            .then(|| number.parse::<u64>().ok())\n            .flatten()\n            .filter(|_| false)'),
     ('no line at the start','let memory = memory.filter(|memory| Self::ENFORCED && !prepared && *memory < Self::LIBRARY)?;','let memory = memory.filter(|memory| Self::ENFORCED && !prepared && *memory < Self::LEAST)?;'),
     ('the line at the start also when the library is prepared','let memory = memory.filter(|memory| Self::ENFORCED && !prepared && *memory < Self::LIBRARY)?;','let memory = memory.filter(|memory| Self::ENFORCED && *memory < Self::LIBRARY)?;'),
    ]
    def run(self):
        original=open('src/main.rs').read()
        print('unchanged:',self.test(),flush=True)
        for name,old,new in self.CASES:
            flat=' '.join(original.split())
            if original.count(old)!=1:
                print(f'{name}: pattern found {original.count(old)} times',flush=True); continue
            open('src/main.rs','w').write(original.replace(old,new))
            print(f'{name}:',self.test(),flush=True)
        open('src/main.rs','w').write(original)
    def test(self):
        ran=subprocess.run(['cargo','test','--test','acceptance','_limit_of_memory_'],capture_output=True,text=True)
        lines=[l for l in (ran.stdout+ran.stderr).splitlines() if l.startswith('test result') or l.endswith('FAILED') or l.startswith('error')]
        return ' | '.join(lines)[:600]
Mutations().run()
