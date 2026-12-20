import subprocess, sys, shutil, os
T=os.environ['TMPDIR']; src=T+'/wt/src/main.rs'; orig=open(T+'/main.rs.orig').read()
M=[
 ("M1 no replacement text", "(Err(error), Some(_)) => Ok(Self::stated(&error)),", "(Err(error), Some(_)) => Err(error),"),
 ("M2 no change of folder", "        let library = Path::new(library);\n        let apart", "        if true {\n            return Ok(());\n        }\n        let library = Path::new(library);\n        let apart"),
 ("M3 closing line names the resolved path", "self.sources.refuse(path);", "self.sources.refuse(&plain);"),
 ("M4 stated never recognises OUTSIDE", "        let reason = match refused {", "        let reason = match refused && false {"),
 ("M5 stated always says OUTSIDE", "        let reason = match refused {", "        let reason = match refused || true {"),
 ("M6 apart not checked for emptiness", "        match fs::read_dir(\".\")?.next() {\n            None => Ok(()),", "        match fs::read_dir(\".\")?.next() {\n            _ if true => Ok(()),\n            None => Ok(()),"),
 ("M7 change into the served folder instead of apart", "        std::env::set_current_dir(&apart)?;\n        match fs::read_dir(\".\")?.next() {", "        std::env::set_current_dir(&apart)?;\n        match fs::read_dir(\".\")?.filter(|_| false).next() {"),
 ("M8 error of the change dropped", "            && let Err(error) = Self::placed(library)\n        {", "            && let Err(error) = Self::placed(library)\n            && false\n        {"),
]
names=["behind_the_interface_the_compiler_reads","behind_the_interface_a_local_library_shows","behind_the_interface_the_analysis_refuses","while_the_interface_is_on_a_path_in_a_message"]
out=open(T+'/mutations.txt','w')
for name,old,new in M:
    assert orig.count(old)==1,(name,orig.count(old))
    open(src,'w').write(orig.replace(old,new))
    r=subprocess.run(["cargo","test","-j","4","--test","acceptance","--"]+names+["--test-threads","3"],cwd=T+'/wt',capture_output=True,text=True)
    lines=[l for l in r.stdout.splitlines() if l.startswith("test ") and ("FAILED" in l or "ok" in l)]
    built="error[" not in r.stderr and "could not compile" not in r.stderr
    red=[l for l in lines if "FAILED" in l]
    verdict=("RED" if red else "GREEN (not caught)") if built else "DID NOT BUILD"
    print(name,"->",verdict,file=out); [print("   ",l,file=out) for l in lines]; out.flush()
    if not built: print(r.stderr[-1500:],file=out)
open(src,'w').write(orig)
print("restored",file=out)
