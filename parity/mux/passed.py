"""Splits `poll_track` of moq-mux's `container/source.rs` where it has a frame, so that `source.rs` here can give it one."""

import pathlib
import sys

FROM = "\t\t\tlet Some(transform) = self.transform.as_mut() else {\n"
SPLIT = """\t\t\treturn self.passed(frame, arrived, fresh);
\t\t}
\t}

\tpub(crate) fn passed(&mut self, frame: Frame, arrived: kio::clock::Instant, fresh: bool) -> Poll<crate::Result<Option<Event>>> {
\t\tlet mut taken = Some((frame, arrived));
\t\tloop {
\t\t\tlet Some((frame, arrived)) = taken.take() else {
\t\t\t\treturn Poll::Pending;
\t\t\t};
"""

path = pathlib.Path(sys.argv[1])
text = path.read_text()
if text.count(FROM) != 1:
    sys.exit(f"{path} has no such place")
path.write_text(text.replace(FROM, SPLIT + FROM))
