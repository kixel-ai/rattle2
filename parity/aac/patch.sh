#!/usr/bin/env bash
# Has oxideav-aac call the functions of our `hooks.rs`, if a thread sets some, in place of its own filterbanks and Huffman decoder.
# `snek` gets that crate into `.tmp/aac`.
set -euo pipefail

cd "$(dirname "$0")/../.."
source=.tmp/aac/oxideav/src
if grep -q "mod hooks;" "$source/lib.rs"; then
	exit
fi
python3 -I - "$source" <<'PYTHON'
import sys

source = sys.argv[1]
path = f"{source}/filterbank.rs"
text = open(path).read()
test = "            return self.synthesize_low_delay(spec);\n        }\n"
assert text.count(test) == 1
at = text.index(test) + len(test)
text = text[:at] + """        if let (Some(hooks), FrameFamily::Lc1024) = (crate::hooks::get(), self.family) {
            let before = self.prev_shape().unwrap_or(ics_info.window_shape);
            let mut out = vec![0.0; 1024];
            let shapes = [before, ics_info.window_shape];
            (hooks.synthesize)(spec, ics_info.window_sequence, shapes, &mut self.overlap, &mut out);
            self.prev_shape = Some(ics_info.window_shape);
            return Ok(out);
        }
""" + text[at:]
open(path, "w").write(text)

path = f"{source}/sbr_qmf.rs"
text = open(path).read()
for name, size, call in [
    ("AnalysisQmf", 32, "return Ok((hooks.split)(samples, &mut self.x));"),
    ("SynthesisQmf", 64, "return Ok((hooks.join)(bands, &mut self.v));"),
]:
    given = "samples" if name == "AnalysisQmf" else "bands"
    start = text.index(f"impl {name} {{")
    test = f"if {given}.len() != {size} {{\n            return Err(Error::SbrQmfInvalid);\n        }}\n"
    at = text.index(test, start) + len(test)
    text = text[:at] + f"        if let Some(hooks) = crate::hooks::get() {{\n            {call}\n        }}\n" + text[at:]
open(path, "w").write(text)

path = f"{source}/spectral_data.rs"
text = open(path).read()
line = "let fast = crate::spectral_fast::book(cb);\n"
assert text.count(line) == 1
at = text.index(line)
text = text[:at] + """if let Some(hooks) = crate::hooks::get() {
                    let mut rest = *reader;
                    let mut data = vec![];
                    while data.len() < 4 * (end - start) + 8 && rest.bits_remaining() > 0 {
                        let count = rest.bits_remaining().min(8) as u32;
                        data.push((rest.read_u32(count).map_err(|_| Error::UnexpectedEnd)? << (8 - count)) as u8);
                    }
                    let used = (hooks.spectral)(&data, cb, &mut buf[start..end]).ok_or(Error::UnexpectedEnd)?;
                    reader.skip(used).map_err(|_| Error::UnexpectedEnd)?;
                    continue;
                }
                """ + text[at:]
open(path, "w").write(text)
with open(f"{source}/lib.rs", "a") as lib:
    lib.write('\n#[path = "../../../../parity/aac/oxideav/hooks.rs"]\npub mod hooks;\n')
PYTHON
