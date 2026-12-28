"""Runs a program and says how much memory it needed at most. A Mac counts this in bytes, Linux in kilobytes, and /usr/bin/time is not on every computer."""
import os, subprocess, sys, tempfile, threading


def megabytes(usage):
    return usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024) / 1e6


def run(args, timeout):
    """(end code, what it wrote, its messages, megabytes). A program that needs longer is ended; then the end code is not 0."""
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        p = subprocess.Popen(args, stdout=out, stderr=err)
        clock = threading.Timer(timeout, p.kill)
        clock.start()
        try:
            _, status, usage = os.wait4(p.pid, 0)
        finally:
            clock.cancel()
        p.returncode = os.waitstatus_to_exitcode(status)
        out.seek(0)
        err.seek(0)
        return p.returncode, out.read(), err.read(), megabytes(usage)
