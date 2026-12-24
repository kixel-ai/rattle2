#!/usr/bin/env bash
# Opens what is private to a file of kuic, which `snek` gets into `.tmp/kuic_wire`.
set -euo pipefail

cd "$(dirname "$0")/../.."
kuic=.tmp/kuic_wire/moq/rs/kuic/src
cat $kuic/transport_parameters.rs parity/kuic_wire/src/reserved.rs >$kuic/opened_parameters.rs
