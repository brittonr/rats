#!/usr/bin/env python3
"""Run a command under a fixed-size PTY and execute a timed action list.

Records every PTY byte chunk with monotonic timestamps into a JSONL trace and
the raw stream to <out>.raw. Actions are applied from a JSON file:
  [{"at": 20.0, "type": "key", "data": "i"},
   {"at": 30.0, "type": "write", "path": "...", "old": "...", "new": "..."},
   {"at": 40.0, "type": "signal", "signal": "SIGTERM"}]
Timestamps are seconds after the child exec.

`wait_for` blocks later actions until its pattern appears in the captured
stream (`{"at": 20.0, "type": "wait_for", "pattern": "Count:", "timeout": 90}`),
and `delay` holds later actions for `{"seconds": 1.0}` after it is reached.
They make a timeline wait for a frame or a patch report instead of guessing
how long the JIT takes.
"""
import argparse
import fcntl
import json
import os
import pty
import re
import select
import signal
import struct
import sys
import termios
import time


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--timeline", required=True)
    ap.add_argument("--rows", type=int, default=30)
    ap.add_argument("--cols", type=int, default=100)
    ap.add_argument("--total", type=float, default=180.0)
    ap.add_argument("--stdin-eof-at", type=float, default=None)
    ap.add_argument("cmd", nargs=argparse.REMAINDER)
    args = ap.parse_args()
    cmd = args.cmd
    if cmd and cmd[0] == "--":
        cmd = cmd[1:]

    with open(args.timeline, encoding="utf-8") as fh:
        timeline = json.load(fh)
    by_at = sorted(timeline, key=lambda a: float(a["at"]))

    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", args.rows, args.cols, 0, 0))

    env = dict(os.environ)
    child = os.fork()
    if child == 0:
        os.setsid()
        fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
        os.dup2(slave, 0)
        os.dup2(slave, 1)
        os.dup2(slave, 2)
        os.close(master)
        os.close(slave)
        os.chdir(args.dir)
        os.execvpe(cmd[0], cmd, env)
    os.close(slave)

    trace_path = args.out + ".jsonl"
    raw_path = args.out + ".raw"
    trace = open(trace_path, "w", encoding="utf-8")
    raw = open(raw_path, "wb")
    seen = bytearray()
    start = time.monotonic()
    next_action = 0
    pending_wait = None
    status = None
    raw_bytes = 0
    while True:
        now = time.monotonic()
        elapsed = now - start
        while next_action < len(by_at) and float(by_at[next_action]["at"]) <= elapsed:
            action = by_at[next_action]
            kind = action["type"]
            if kind == "wait_for":
                if pending_wait is None:
                    pending_wait = {"start": elapsed, "pattern": action["pattern"],
                                    "regex": bool(action.get("regex", False))}
                text = seen.decode("utf-8", "replace")
                if pending_wait["regex"]:
                    found = re.search(pending_wait["pattern"], text) is not None
                else:
                    found = pending_wait["pattern"] in text
                waited = elapsed - pending_wait["start"]
                if found or waited > float(action.get("timeout", 120.0)):
                    trace.write(json.dumps({"t": round(elapsed, 3), "event": "wait-for",
                                            "pattern": pending_wait["pattern"],
                                            "waited_s": round(waited, 3),
                                            "result": "found" if found else "timeout"}) + "\n")
                    trace.flush()
                    pending_wait = None
                    next_action += 1
                    continue
                break
            if kind == "delay":
                if pending_wait is None:
                    pending_wait = {"start": elapsed, "seconds": float(action["seconds"])}
                remaining = pending_wait["seconds"] - (elapsed - pending_wait["start"])
                if remaining > 0:
                    break
                trace.write(json.dumps({"t": round(elapsed, 3), "event": "delay",
                                        "seconds": pending_wait["seconds"]}) + "\n")
                trace.flush()
                pending_wait = None
                next_action += 1
                continue
            next_action += 1
            if kind == "key":
                data = action["data"].encode()
                try:
                    os.write(master, data)
                    event = {"t": round(elapsed, 3), "event": "key", "data": action["data"]}
                except OSError as exc:
                    event = {"t": round(elapsed, 3), "event": "key-error", "error": str(exc)}
            elif kind == "write":
                path = action["path"]
                with open(path, "r", encoding="utf-8") as fh:
                    text = fh.read()
                old = action["old"]
                new = action["new"]
                count = text.count(old)
                if count != 1:
                    event = {"t": round(elapsed, 3), "event": "write-error",
                             "path": path, "old_count": count}
                else:
                    with open(path, "w", encoding="utf-8") as fh:
                        fh.write(text.replace(old, new, 1))
                    event = {"t": round(elapsed, 3), "event": "edit", "path": path,
                             "old": old, "new": new}
            elif kind == "signal":
                sig = getattr(signal, action["signal"])
                try:
                    os.kill(child, sig)
                    event = {"t": round(elapsed, 3), "event": "signal", "signal": action["signal"]}
                except ProcessLookupError:
                    event = {"t": round(elapsed, 3), "event": "signal-gone", "signal": action["signal"]}
            elif kind == "note":
                event = {"t": round(elapsed, 3), "event": "note", "data": action["data"]}
            elif kind == "exec":
                import subprocess
                argv = [a.replace("{child}", str(child)) for a in action["argv"]]
                proc = subprocess.run(argv, cwd=action.get("cwd"), env=env,
                                      capture_output=True, text=True, timeout=action.get("timeout", 60))
                event = {"t": round(elapsed, 3), "event": "exec", "argv": action["argv"],
                         "code": proc.returncode, "stdout": proc.stdout, "stderr": proc.stderr}
            else:
                event = {"t": round(elapsed, 3), "event": "unknown", "action": action}
            trace.write(json.dumps(event) + "\n")
            trace.flush()
        if elapsed > args.total:
            try:
                os.kill(child, signal.SIGKILL)
            except ProcessLookupError:
                pass
            trace.write(json.dumps({"t": round(elapsed, 3), "event": "timeout"}) + "\n")
            trace.flush()
            break
        ready, _, _ = select.select([master], [], [], 0.1)
        if master in ready:
            try:
                chunk = os.read(master, 65536)
            except OSError:
                chunk = b""
            if chunk:
                raw.write(chunk)
                raw.flush()
                seen.extend(chunk)
                if len(seen) > 4 * 1024 * 1024:
                    del seen[: len(seen) - 4 * 1024 * 1024]
                trace.write(json.dumps({"t": round(elapsed, 3), "event": "out",
                                        "bytes": len(chunk),
                                        "data": chunk.decode("utf-8", "replace")}) + "\n")
                trace.flush()
                raw_bytes += len(chunk)
            else:
                pid, st = os.waitpid(child, os.WNOHANG)
                if pid == child:
                    status = st
                    trace.write(json.dumps({"t": round(elapsed, 3), "event": "eof",
                                            "status": st}) + "\n")
                    trace.flush()
                    break
        pid, st = os.waitpid(child, os.WNOHANG)
        if pid == child:
            status = st
            trace.write(json.dumps({"t": round(elapsed, 3), "event": "exit",
                                    "status": st}) + "\n")
            trace.flush()
            # drain
            while True:
                ready, _, _ = select.select([master], [], [], 0.1)
                if master not in ready:
                    break
                try:
                    chunk = os.read(master, 65536)
                except OSError:
                    break
                if not chunk:
                    break
                raw.write(chunk)
                raw_bytes += len(chunk)
            break
    raw.close()
    trace.close()
    if status is None:
        print(json.dumps({"status": "timeout", "raw_bytes": raw_bytes}))
        return 124
    if os.WIFEXITED(status):
        code = os.WEXITSTATUS(status)
        print(json.dumps({"status": "exited", "code": code, "raw_bytes": raw_bytes}))
        return code
    if os.WIFSIGNALED(status):
        print(json.dumps({"status": "signaled", "signal": os.WTERMSIG(status),
                          "raw_bytes": raw_bytes}))
        return 128 + os.WTERMSIG(status)
    print(json.dumps({"status": "unknown", "raw_bytes": raw_bytes}))
    return 1


if __name__ == "__main__":
    sys.exit(main())
