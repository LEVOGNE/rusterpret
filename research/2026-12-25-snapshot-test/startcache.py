import os, subprocess, sys, time, urllib.request
T = os.environ["TMPDIR"]


class Start:
    def __init__(self, label, binary, cache, port):
        self.label, self.binary, self.cache, self.port = label, binary, cache, port

    def run(self):
        work = f"{T}/startcache-work"
        os.makedirs(work, exist_ok=True)
        open(f"{work}/hello.rs", "w").write("pub fn run() -> i32 {\n    6 * 7\n}\n")
        env = dict(os.environ, RUSTERPRET_CACHE=self.cache)
        log = open(f"{work}/serve.log", "w")
        began = time.monotonic()
        server = subprocess.Popen([self.binary, "serve", "hello.rs", "--port", str(self.port)], cwd=work, stdout=log, stderr=subprocess.STDOUT, env=env)
        try:
            while "http://" not in open(f"{work}/serve.log").read():
                if server.poll() is not None:
                    raise RuntimeError(open(f"{work}/serve.log").read())
                time.sleep(0.005)
            address = time.monotonic() - began
            body = urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=600).read().decode()
            answer = time.monotonic() - began
            time.sleep(1.5)
            told = [line for line in open(f"{work}/serve.log").read().splitlines() if "cache folder holds" in line]
        finally:
            server.terminate()
            server.wait()
        began = time.monotonic()
        listed = subprocess.run([self.binary, "cache"], capture_output=True, text=True, env=env)
        cache = time.monotonic() - began
        print(f"{self.label}: address after {address:.3f} s, first answer {body!r} after {answer:.3f} s, `rusterpret cache` {cache:.3f} s with {len(listed.stdout.splitlines())} lines; {told[0][:110] if told else 'no line about other versions'}", flush=True)


Start(sys.argv[1], sys.argv[2], sys.argv[3], 29722).run()
