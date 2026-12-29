"""Log only aggregate machine CPU ticks and load average every ten seconds."""
import ctypes as c
from datetime import datetime, timezone
import json
import os
import select
import sys
import time

lib = c.CDLL("/usr/lib/libSystem.B.dylib")
lib.mach_host_self.restype = c.c_uint
lib.host_statistics.argtypes = [c.c_uint, c.c_int, c.POINTER(c.c_int), c.POINTER(c.c_uint)]
host = lib.mach_host_self()
start = time.monotonic()
watch = select.kqueue()
pid = int(sys.argv[1])
watch.control([select.kevent(pid, filter=select.KQ_FILTER_PROC, flags=select.KQ_EV_ADD,
                             fflags=select.KQ_NOTE_EXIT)], 0, 0)
while True:
    ticks = (c.c_uint * 4)()
    count = c.c_uint(4)
    code = lib.host_statistics(host, 3, c.cast(ticks, c.POINTER(c.c_int)), c.byref(count))
    if code or count.value != 4:
        raise RuntimeError(f"host_statistics returned {code} with {count.value} counters")
    print(json.dumps({"at": datetime.now(timezone.utc).isoformat(),
                      "seconds": time.monotonic() - start, "load": os.getloadavg(),
                      "ticks_user_system_idle_nice": list(ticks)}), flush=True)
    if watch.control(None, 1, 10):
        break
