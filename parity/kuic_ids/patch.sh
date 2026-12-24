#!/usr/bin/env bash
# Replaces a file of kuic's, which `snek` gets into `.tmp/kuic_ids` without it. Its own keeps what a log goes to, which no setting
# that we port reads.
set -euo pipefail

cd "$(dirname "$0")/../.."
echo '#[derive(Clone)] pub struct Stream;' >.tmp/kuic_ids/moq/rs/kuic/src/config/transport/qlog.rs
