# shellcheck shell=bash disable=SC2034
# The Rattle that everything here is tested with, and where its checkout and build live.
RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
# The compiler that `just bootstrap` built from that commit. Others got the same file:
# https://github.com/anthropics/rattle/issues/13
RATTLE_SHA256=f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
# An unofficial copy of that file, since Anthropic publishes none. Only the hash makes it trusted.
RATTLE_URL=https://github.com/irhamuba/rattle-prebuilt/releases/download/v0.0.0-3237c1496/rattle
RATTLE_CACHE=${XDG_CACHE_HOME:-$HOME/.cache}/rattle2/$RATTLE_COMMIT
