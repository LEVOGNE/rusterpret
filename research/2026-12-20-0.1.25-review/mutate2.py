import subprocess, os
T=os.environ['TMPDIR']; src=T+'/wt/src/main.rs'; orig=open(T+'/main.rs.orig2').read()
M=[
 ("D1 canonicalize again behind the interface", "                    true => Err(io::Error::other(\"no place is asked of the file system\")),", "                    true => fs::canonicalize(&joined),"),
 ("D2 page path bound=false", "        notices.placed(&job.root, !job.within.is_empty());\n        let refused", "        notices.placed(&job.root, false);\n        let refused"),
 ("D3 library path bound=false", "                    notices.placed(&job.root, !job.within.is_empty());\n                    crafted", "                    notices.placed(&job.root, false);\n                    crafted"),
]
names=["behind_the_interface_the_compiler_reads","behind_the_interface_a_local_library_shows","behind_the_interface_the_analysis_refuses","while_the_interface_is_on_a_path_in_a_message"]
out=open(T+'/mutations2.txt','w')
for name,old,new in M:
    assert orig.count(old)==1,(name,orig.count(old))
    open(src,'w').write(orig.replace(old,new))
    r=subprocess.run(["cargo","test","-j","4","--test","acceptance","--"]+names+["--test-threads","3"],cwd=T+'/wt',capture_output=True,text=True)
    lines=[l for l in r.stdout.splitlines() if l.startswith("test ")]
    built="could not compile" not in r.stderr
    print(name,"->",("RED" if any("FAILED" in l for l in lines) else "GREEN (not caught)") if built else "DID NOT BUILD",file=out)
    [print("   ",l,file=out) for l in lines]; out.flush()
open(src,'w').write(orig)
r=subprocess.run(["cargo","test","-j","4","--test","acceptance","--"]+names+["--test-threads","3"],cwd=T+'/wt',capture_output=True,text=True)
print("unchanged:",[l for l in r.stdout.splitlines() if l.startswith("test result")],file=out)
print("restored",file=out)
