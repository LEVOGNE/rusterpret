"""Compare ordinary create-on-open of an existing private file through internal links."""
from pathlib import Path
import run

PAGE = '''
use std::fs::OpenOptions;
use std::io::Write;
pub fn run(n: usize) -> String {
    let path = format!("chain-{n}/link-01");
    let result = OpenOptions::new().write(true).create(true).open(path)
        .and_then(|mut file| file.write_all(b"changed\n"));
    format!("{:?}", result.map_err(|error| (error.kind(), error.raw_os_error())))
}
'''.replace('changed\n', r'changed\n')

def main():
    native, site = run.pair_dir('terminal-create')
    run.page(site, 'create', PAGE)
    test = run.compile_('terminal-create', PAGE, run.main_pair('n','','n.parse().unwrap()'))
    counts = (32,33)
    for folder in (native,site):
        for count in counts:
            chain = folder/f'chain-{count}'
            chain.mkdir()
            (chain/'target.txt').write_bytes(b'fixture\n')
            for n in range(1,count+1):
                (chain/f'link-{n:02}').symlink_to(f'link-{n+1:02}' if n<count else 'target.txt')
    with run.serve('terminal-create',site) as port:
        for count in counts:
            files=[folder/f'chain-{count}/target.txt' for folder in (native,site)]
            before=[f.read_bytes().hex() for f in files]
            result=run.exec_([test,str(count)],native)
            reply=run.body(port,'create',n=count)
            after=[f.read_bytes().hex() for f in files]
            run.compare('b15-create-terminal',dict(links=count,before=before,after=after),
                        result,reply,result['stdout']==reply['body'] and after[0]==after[1])

if __name__=='__main__':
    run.ports('vor create-Nachlauf')
    try:
        main()
    finally:
        run.remnants()
        run.ports('nach create-Nachlauf')
