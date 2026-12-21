#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run two disposable peers in separate, unbridged Linux network namespaces."""

import pwd
import os
from pathlib import Path
import re
import subprocess
import sys


def ip(*args):
    subprocess.run(["sudo", "-n", "ip", *args], check=True)


def exercise(binary, subnet, discover):
    spaces = []
    try:
        for i in range(2):
            name = f"momentum-{os.getpid()}-{i}"
            ip("netns", "add", name)
            spaces.append(name)
        ip("-n", spaces[0], "link", "add", "ls0", "type", "veth",
           "peer", "name", "ls1", "netns", spaces[1])
        for i, ns in enumerate(spaces):
            ip("-n", ns, "addr", "add", f"{subnet}.{i + 1}/24", "dev", f"ls{i}")
            for nic in ["lo", f"ls{i}"]:
                ip("-n", ns, "link", "set", nic, "up")

        def peer(index, *env):
            return [
                "sudo", "-n", "ip", "netns", "exec", spaces[index],
                "runuser", "-u", pwd.getpwuid(os.getuid()).pw_name, "--", "env", "-u",
                "MOMENTUM_TEST_PEER", *env, "timeout", "45", str(binary),
                "routed_two_host_exchange", "--ignored", "--nocapture", "--test-threads=1",
            ]

        with subprocess.Popen(peer(0), stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True) as first:
            for line in first.stdout:
                match = re.search(r"Disposable peer (\d+) (\d{6})", line)
                if match:
                    break
            else:
                raise RuntimeError("test listener never opened")
            target = "discover" if discover else f"{subnet}.1:{match[1]}"
            second = subprocess.run(peer(1, f"MOMENTUM_TEST_PEER={target}"),
                                    text=True, input=match[2] + "\n", capture_output=True)
            first.communicate()
            if first.returncode or second.returncode or "1 passed" not in second.stdout:
                raise RuntimeError(f"peer exit codes: {first.returncode}, {second.returncode}")
            print("LAN discovery passed" if discover else "Direct overlay address passed")
    finally:
        for name in spaces:
            ip("netns", "delete", name)


if __name__ == "__main__":
    if len(sys.argv) != 2 or os.getuid() == 0:
        sys.exit("Run as an ordinary user with the momentum-core test binary as argument")
    runner = Path(sys.argv[1]).resolve(strict=True)
    exercise(runner, "192.168.77", True)
    exercise(runner, "100.88.9", False)
