import sys

sys.path.insert(0, sys.argv.pop(1))
import measure


class Steady(measure.Measurement):
    QUIET = 24.0
    SHARED = 24.0


sys.exit(Steady.main())
