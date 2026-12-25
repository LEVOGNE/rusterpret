import os,subprocess,shlex,re,sys,pathlib
level=sys.argv[1]
T=os.environ["TMPDIR"]; M=f"{T}/ovf/mircmp/o{level}"; TC="/srv/az5-runner/.rustup/toolchains/nightly-2026-11-14-x86_64-unknown-linux-gnu"
pathlib.Path(M+"/a").mkdir(parents=True,exist_ok=True); pathlib.Path(M+"/b").mkdir(parents=True,exist_ok=True)
P=T+"/ovf/p"
s=open(P+"/Cargo.toml").read(); s=re.sub(r"opt-level = \d",f"opt-level = {level}",s); open(P+"/Cargo.toml","w").write(s)
args=[a for a in open(T+"/ovf/craft-args.txt").read().split("\n")[1:] if a]
out=[];i=0
while i<len(args):
    a=args[i]
    if a=="--out-dir": i+=2; continue
    if a.startswith("--emit"): i+=1; continue
    if a.startswith("opt-level="): out.append(f"opt-level={level}"); i+=1; continue
    if a.startswith("-Cincremental="): out.append("-Cincremental="+M+"/a/inc"); i+=1; continue
    out.append(a); i+=1
out+=["--emit=metadata,mir="+M+"/a/l.mir","--out-dir",M+"/a"]
r=subprocess.run([TC+"/bin/rustc"]+out,cwd=P,capture_output=True,text=True); assert r.returncode==0, r.stderr[-500:]
env=dict(os.environ,CARGO_TARGET_DIR=M+"/tb")
subprocess.run(["cargo","clean","-q"],cwd=P,env=env)
d=subprocess.run(["cargo","build","--offline","-v"],cwd=P,env=env,capture_output=True,text=True)
lines=[l.strip()[len("Running `"):-1] for l in d.stderr.splitlines() if "Running `" in l]
line=[l for l in lines if "--crate-name l " in l][0]
parts=shlex.split(line); at=next(i for i,p in enumerate(parts) if p.endswith("/rustc")); a2=parts[at+1:]
out=[];i=0
while i<len(a2):
    a=a2[i]
    if a in("--out-dir","--emit"): i+=2; continue
    if a.startswith("--emit="): i+=1; continue
    if a=="-C" and a2[i+1].startswith("incremental="): out+=["-C","incremental="+M+"/b/inc"]; i+=2; continue
    out.append(a); i+=1
out+=["--emit=metadata,mir="+M+"/b/l.mir","--out-dir",M+"/b"]
r=subprocess.run([TC+"/bin/rustc"]+out,cwd=P,capture_output=True,text=True); assert r.returncode==0, r.stderr[-500:]
same=open(M+"/a/l.mir","rb").read()==open(M+"/b/l.mir","rb").read()
def exports(rmeta, root):
    e=dict(os.environ,LD_LIBRARY_PATH=TC+"/lib",PROBE_EXTERN="l")
    r=subprocess.run([T+"/ovf/probe/target/release/monoprobe","--sysroot",root,"--crate-name","pg","--edition=2024",T+"/ovf/pg.rs","--crate-type","lib","--emit=metadata","--extern","l="+rmeta,"--out-dir",M],env=e,capture_output=True,text=True)
    assert r.returncode==0, r.stderr[-800:]
    return set(re.sub(r"Cs[0-9A-Za-z]*_","C_",x) for x in r.stdout.split())
ra=[x for x in os.listdir(M+"/a") if x.endswith(".rmeta")][0]; rb=[x for x in os.listdir(M+"/b") if x.endswith(".rmeta")][0]
crafted_root=args[args.index("--sysroot")+1]
ea,eb=exports(M+"/a/"+ra,crafted_root),exports(M+"/b/"+rb,TC)
print(f"opt-level {level}: MIR byte-identical {same}; exports Rusterpret {len(ea)}, native {len(eb)}, both {len(ea&eb)}")
