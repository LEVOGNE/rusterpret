#!/usr/bin/env python3
"""Inject the listener-port guard before executing test binaries."""
import os
from pathlib import Path
import sys

evidence = Path(__file__).resolve().parent
os.environ["DYLD_INSERT_LIBRARIES"] = str(evidence.parent / "limit-ports.dylib")
os.environ["AZ5_BIND_LOG"] = str(evidence / "binds.log")
os.execv(sys.argv[1], sys.argv[1:])
