#!/usr/bin/env bash
# Downloads kuic's files that `rattle/kuic_base`, `rattle/kuic_buffer`, `rattle/kuic_wire`, `rattle/kuic_ids` and `rattle/kuic_recovery` port into `.tmp/kuic`, as they were when `rattle/moq.tsv` pinned them.
set -euo pipefail

cd "$(dirname "$0")/../.."
# rustfmt and rustc would read any other file there.
mkdir -p .tmp/kuic/{range_set,connection,config/transport}
prefix=rs/kuic/src/
while read -r commit blob path; do
	if [[ "$path" != "$prefix"* ]]; then continue; fi
	# Those that `rattle/qmux` ports. `parity/qmux/fetch.sh` gets them, with all of kuic.
	case ${path#"$prefix"} in connection/mux/* | connection/streams/* | connection/{datagram,waits}.rs) continue ;; esac
	file=.tmp/kuic/${path#"$prefix"}
	if [ "$(git hash-object "$file" 2>/dev/null)" = "$blob" ]; then continue; fi
	curl -fsSL --retry 3 -o "$file" "https://raw.githubusercontent.com/moq-dev/moq/$commit/$path"
	if [ "$(git hash-object "$file")" != "$blob" ]; then
		echo "$path isn't the file that rattle/moq.tsv has" >&2
		exit 1
	fi
done <rattle/moq.tsv
# Its own keeps what it writes to, which no setting that we port reads.
echo '#[derive(Clone)] pub struct Stream;' >.tmp/kuic/config/transport/qlog.rs
# Private there, so these need doors.
cat .tmp/kuic/transport_parameters.rs parity/kuic_wire/src/reserved.rs >.tmp/kuic/opened_parameters.rs
cat .tmp/kuic/connection/spaces.rs parity/kuic_recovery/src/opened.rs >.tmp/kuic/connection/opened_spaces.rs
