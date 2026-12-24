"""Starts a program with capabilities to lose, though the test has none."""

import os


def as_root():
    """A `preexec_fn`: puts the child in a new user namespace, whose root is this user. It is the child's alone."""
    user = os.getuid()
    os.unshare(os.CLONE_NEWUSER)
    with open("/proc/self/uid_map", "w") as map:
        map.write(f"0 {user} 1")
