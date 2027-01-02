#!/bin/sh
set -eu
exec cc -o "$1" tests/image/rattle/fixture/native.c tests/image/.tmp/proofs/fixture.foreign/imports.o
