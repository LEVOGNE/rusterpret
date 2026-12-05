import sys
import time
from pathlib import Path

T = Path("/srv/az5-runner/.az5-runner/tmp/d18162b3b1294e9db768a164bb4ee8fc")
sys.path.insert(0, str(T / "crate"))
import measure


class Patient:
    original = staticmethod(measure.Port.free)
    LIMIT = 2.0

    @staticmethod
    def free(port):
        begun = time.monotonic()
        retried = 0
        while True:
            try:
                Patient.original(port)
            except RuntimeError:
                if time.monotonic() - begun < Patient.LIMIT:
                    retried += 1
                    time.sleep(0.01)
                    continue
                raise
            waited = time.monotonic() - begun
            if retried:
                print(f"{time.strftime('%H:%M:%S')} port {port} was free after {waited * 1000:.0f} ms", flush=True)
            return


measure.Port.free = Patient.free
sys.argv = ["measure.py"] + sys.argv[1:]
sys.exit(measure.Measurement.main())
