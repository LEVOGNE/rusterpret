import subprocess
class Mutations:
    OLD='memory\n            .filter(|memory| Self::ENFORCED && report.trim_end().ends_with(&Self::strain(*memory)))'
    CASES=[
     ('A1: the field without the option of the server',OLD,'memory.or(Some(1024))\n            .filter(|memory| Self::ENFORCED && report.trim_end().ends_with(&Self::strain(*memory)))'),
     ('A1: the field with any number the report ends with',OLD,'memory.filter(|_| Self::ENFORCED && report.trim_end().ends_with(&format!(" MiB of address space (`{}`).", Self::MEMORY)))'),
     ('no field in the data',OLD,'memory.filter(|_| false && report.is_empty())'),
    ]
    def run(self):
        original=open('src/main.rs').read()
        flat=original
        for name,old,new in self.CASES:
            if original.count(old)!=1:
                print(f'{name}: pattern found {original.count(old)} times',flush=True); continue
            open('src/main.rs','w').write(original.replace(old,new))
            print(f'{name}:',self.test(),flush=True)
        open('src/main.rs','w').write(original)
    def test(self):
        out=[]
        for arguments in (['--bin','rusterpret','limits'],['--test','acceptance','_limit_of_memory_']):
            ran=subprocess.run(['cargo','test']+arguments,capture_output=True,text=True)
            out+=[l for l in (ran.stdout+ran.stderr).splitlines() if l.startswith('test result') or l.endswith('FAILED') or l.startswith('error[') or l.startswith('error: could not compile `rusterpret`')]
        return ' | '.join(out)[:500]
Mutations().run()
