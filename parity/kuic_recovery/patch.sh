#!/usr/bin/env bash
# Opens what is private to files of kuic, which `snek` gets into `.tmp/kuic_recovery`, and replaces the one that keeps what a log
# goes to, which no setting that we port reads.
set -euo pipefail

cd "$(dirname "$0")/../.."
kuic=.tmp/kuic_recovery/moq/rs/kuic/src
echo '#[derive(Clone)] pub struct Stream;' >$kuic/config/transport/qlog.rs
cat $kuic/transport_parameters.rs parity/kuic_wire/src/reserved.rs >$kuic/opened_parameters.rs
cat $kuic/connection/spaces.rs parity/kuic_recovery/src/opened.rs >$kuic/connection/opened_spaces.rs
# The functions of kuic's connection that change its keys and open packets, for the connection in `src/connection/api/sealing.rs`.
perl -0ne '
	my $cut = "// Cut out of `mod.rs` by `patch.sh`.\n\nuse super::*;\n\n";
	/^(\/\/\/ Perform key updates .*?^const KEY_UPDATE_MARGIN: .*?;\n)/ms or die "no KEY_UPDATE_MARGIN\n";
	$cut .= "$1\nimpl<R: Keyed> Conn<R> {\n";
	for my $name (qw(update_keys force_key_update decrypt_packet set_key_discard_timer)) {
		/^\t(?:pub\(crate\) )?(fn $name\(.*?^\t\}\n)/ms or die "no $name\n";
		$cut .= "\tpub(super) $1\n";
	}
	print "$cut}\n";
' $kuic/connection/mod.rs >$kuic/connection/cut_keys.rs
