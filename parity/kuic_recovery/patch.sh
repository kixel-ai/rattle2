#!/usr/bin/env bash
# Opens what is private to files of kuic, which `snek` gets into `.tmp/kuic_recovery`, and replaces the one that keeps what a log
# goes to, which no setting that we port reads.
set -euo pipefail

cd "$(dirname "$0")/../.."
kuic=.tmp/kuic_recovery/moq/rs/kuic/src
echo '#[derive(Clone)] pub struct Stream;' >$kuic/config/transport/qlog.rs
cat $kuic/transport_parameters.rs parity/kuic_wire/src/reserved.rs >$kuic/opened_parameters.rs
cat $kuic/connection/spaces.rs parity/kuic_recovery/src/opened.rs >$kuic/connection/opened_spaces.rs
