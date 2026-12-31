import os, subprocess, sys, time, urllib.request, urllib.error


class Probe:
    def __init__(self, binary, port, place, value, options):
        self.port = port
        env = dict(os.environ, RUSTERPRET_CACHE=os.path.join(place, "cache"), RUSTERPRET_TOKEN="probe")
        env.pop("RUST_TARGET_PATH", None)
        if value != "unset":
            env["RUST_TARGET_PATH"] = value
        self.log = open(os.path.join(place, f"server-{value.replace('/', '_')}-{len(options)}.log"), "w")
        self.child = subprocess.Popen([binary, "serve", os.path.join(place, "site"), "--port", str(port), *options], env=env, stdout=self.log, stderr=subprocess.STDOUT)

    def get(self):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=600) as answer:
                return answer.status, answer.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()[:300]

    def run(self):
        try:
            for _ in range(1200):
                try:
                    print(self.get(), flush=True)
                    return
                except OSError:
                    time.sleep(0.5)
        finally:
            self.child.terminate()
            self.child.wait()


Probe(sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5:]).run()
