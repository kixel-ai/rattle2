# shellcheck shell=bash disable=SC2034
# The Rattle that everything here is tested with, and where its checkout and build live.
RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
# The compiler that `just bootstrap` built from that commit. Others got the same file:
# https://github.com/anthropics/rattle/issues/13
RATTLE_SHA256=f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
# That compiler with its logic and standard library, checked and proven, which `just stdlib` built from the same commit.
# It is https://github.com/kixel-ai/rattle2/releases/download/$STDLIB_RELEASE/stdlib.tar.zst, which needs a login.
STDLIB_REPOSITORY=kixel-ai/rattle2
STDLIB_RELEASE=stdlib-3237c149
STDLIB_SHA256=ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa
RATTLE_CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/rattle2/$RATTLE_COMMIT
STDLIB=$RATTLE_CACHE/stdlib-$STDLIB_SHA256
