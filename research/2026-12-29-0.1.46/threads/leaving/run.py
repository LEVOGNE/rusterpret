import os, subprocess, sys, time, urllib.request, urllib.error


class Probe:
    def __init__(self, binary, port, place, cases):
        self.port = port
        self.place = place
        self.cases = cases
        env = dict(os.environ, RUSTERPRET_CACHE=os.path.join(place, "cache"))
        self.log = open(os.path.join(place, "server.log"), "w")
        self.child = subprocess.Popen([binary, "serve", os.path.join(place, "site"), "--port", str(port)], env=env, stdout=self.log, stderr=subprocess.STDOUT)

    def get(self, path):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=300) as answer:
                return answer.status, answer.headers.get("X-Rusterpret-Error-Kind"), answer.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.headers.get("X-Rusterpret-Error-Kind"), error.read().decode()

    def logged(self):
        with open(os.path.join(self.place, "server.log")) as log:
            return log.read()

    def run(self):
        try:
            for _ in range(600):
                try:
                    self.get("/leaving?x=0")
                    break
                except OSError:
                    time.sleep(0.5)
            for x in self.cases:
                before = len(self.logged())
                answer = self.get(f"/leaving?x={x}")
                time.sleep(0.5)
                print("==", x, answer, flush=True)
                print(self.logged()[before:], flush=True)
        finally:
            self.child.terminate()
            self.child.wait()


Probe(sys.argv[1], int(sys.argv[2]), sys.argv[3], [int(x) for x in sys.argv[4:]]).run()
