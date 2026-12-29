import os, subprocess, sys, time, urllib.request, urllib.error


class Probe:
    def __init__(self, binary, port, place):
        self.port = port
        env = dict(os.environ, RUSTERPRET_CACHE=os.path.join(place, "cache"))
        self.log = open(os.path.join(place, "server.log"), "w")
        self.child = subprocess.Popen([binary, "serve", os.path.join(place, "site"), "--port", str(port)], env=env, stdout=self.log, stderr=subprocess.STDOUT)

    def get(self, path):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=300) as answer:
                return answer.status, answer.headers.get("X-Rusterpret-Error-Kind"), answer.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.headers.get("X-Rusterpret-Error-Kind"), error.read().decode()

    def run(self):
        try:
            for _ in range(600):
                try:
                    self.get("/held?x=0")
                    break
                except OSError:
                    time.sleep(0.5)
            for x in (0, 1, 2, 3, 10, 11, 12, 20, 21, 22, 23):
                print(x, self.get(f"/held?x={x}"), flush=True)
        finally:
            self.child.terminate()
            self.child.wait()


Probe(sys.argv[1], int(sys.argv[2]), sys.argv[3]).run()
