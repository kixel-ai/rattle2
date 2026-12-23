"""patch.py replace | lockstep CHECKOUT

Puts the translation into a checkout of moq at the commit that `rattle/kongest` was ported from. Each edit has to find
exactly what it replaces.

  replace   Every public constructor of a translated type makes the translation. moq's own BBR3 stays for the private
            `_ablation` knobs, which aren't ported.
  lockstep  moq's own controllers also run the translation, and panic at the first answer that differs.
"""

import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

OURS = Path(__file__).resolve().parent

NEW = """    /// moq's `new`, whose first state is also compared.
    fn new(config: Arc<Config>, init: Init) -> Self {
        let mut new = Self::original(config, init);
        new.end();
        new
    }

"""


def edit(path, *pairs):
    text = path.read_text()
    for old, new in pairs:
        if text.count(old) != 1:
            sys.exit(f"error: {path} has {text.count(old)} of {old!r}")
        text = text.replace(old, new)
    path.write_text(text)


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in ("replace", "lockstep"):
        sys.exit(__doc__)
    mode, moq = sys.argv[1], Path(sys.argv[2])
    src = moq / "rs/kongest/src"
    with tempfile.TemporaryDirectory() as made:
        # In our own checkout, whose toolchain builds `mir2rs`.
        subprocess.run(["cargo", "run", "-q", "-p", "mir2rs", "--", OURS.parent / "mir2rs.toml", made], cwd=OURS, check=True)
        for name in ("api.rs", "mir.rs", "rt.rs", "simd.rs"):
            shutil.copyfile(Path(made) / name, src / name)
    shutil.copyfile(OURS / "translated.rs", src / "translated.rs")
    # The translation counts in nanoseconds from the clock's origin, which only `kio` could read.
    edit(
        moq / "rs/kio/src/clock/instant.rs",
        ("pub(crate) const fn to_nanos", "pub const fn to_nanos"),
        ("pub(crate) const fn from_nanos", "pub const fn from_nanos"),
    )
    modules = """#[rustfmt::skip]
mod api;
#[rustfmt::skip]
mod mir;
#[allow(dead_code, improper_ctypes_definitions, unused_imports, unused_macros, clippy::allow_attributes, reason = "no crate needs all of it")]
#[rustfmt::skip]
mod rt;
#[allow(dead_code, unexpected_cfgs, unused_unsafe, clippy::allow_attributes, reason = "no crate needs all of it, and none declares `mir2rs_scalar`")]
#[rustfmt::skip]
mod simd;
mod translated;
"""
    for name in ("api.rs", "mir.rs"):
        path = src / name
        path.write_text(re.sub(r"^#!\[allow\((.*)\)\]$", r'#![allow(\1, clippy::allow_attributes, clippy::allow_attributes_without_reason)]', path.read_text(), flags=re.M))
    is_ablated = "self.ablation.no_probe_rtt_skip || self.ablation.no_aged_estimate"
    if mode == "replace":
        edit(src / "lib.rs", ("mod unlimited;\n", f"mod unlimited;\n{modules}"))
        rate = src / "rate.rs"
        text = rate.read_text()
        start, end = text.index("/// One path's delivery counters"), text.index("/// The most recently sent packet an ACK")
        rate.write_text(text[:start] + "pub use crate::translated::Delivery;\n\n" + text[end:])
        edit(
            rate,
            ("use crate::{Ack, Loss, Sent};", "use crate::Ack;"),
            ("delivery.delivered.saturating_sub", "delivery.delivered().saturating_sub"),
            ("delivery.lost.saturating_sub", "delivery.lost().saturating_sub"),
        )
        (src / "pacer/payload.rs").write_text(
            "pub use crate::translated::Pacer;\n\n#[cfg(test)]\nuse crate::Instant;\n#[cfg(test)]\nuse std::time::Duration;\n\n"
            "#[cfg(test)]\nconst BYTE: u128 = 8_000_000_000;\n\n#[cfg(test)]\nmod test;\n"
        )
        # These read and write fields that the translation keeps to itself. `lockstep` runs them.
        edit(src / "bbr3/mod.rs", ("#[cfg(test)]\nmod test {", "#[cfg(any())]\nmod test {"), ("#[cfg(test)]\nmod bench;", "#[cfg(any())]\nmod bench;"), ("#[cfg(test)]\nuse std::collections::VecDeque;\n", ""))
        edit(src / "cubic.rs", ("#[cfg(test)]\nmod tests {", "#[cfg(any())]\nmod tests {"))
        for name in ("delivery_counter_ceiling", "loss_counter_ceiling", "application_limit_ceiling"):
            edit(src / "invariants.rs", (f"#[test]\nfn {name}", f"#[cfg(any())]\nfn {name}"))
        edit(
            src / "bbr3/mod.rs",
            ("        Box::new(Bbr3::new(self, init))\n", f"""        #[cfg(feature = "_ablation")]
        if {is_ablated} || self.ablation.probe_rtt_entries.is_some() {{
            return Box::new(Bbr3::new(self, init));
        }}
        Box::new(crate::translated::Bbr3::new(
            self.initial_window,
            self.rtt_step_down,
            self.delay_bound,
            init,
        ))
"""),
        )
        edit(src / "cubic.rs", ("        Box::new(Cubic::new(self, init))\n", "        Box::new(crate::translated::Cubic::new(self.initial_window, init))\n"))
        for name in ("bbr3/mod.rs", "cubic.rs", "rate.rs", "pacer.rs"):
            path = src / name
            path.write_text('#![allow(dead_code, clippy::allow_attributes, reason = "only for the ablations")]\n' + path.read_text())
        # An inner attribute can't come before the module's own doc comment.
        for name in ("rate.rs", "pacer.rs"):
            path = src / name
            first, rest = path.read_text().split("\n", 1)
            docs = re.match(r"(//!.*\n)+", rest)
            path.write_text(docs[0] + first + "\n" + rest[docs.end():])
    else:
        lib = (src / "lib.rs").read_text()
        trait = lib[lib.index("pub trait Controller: Send + Sync {"):]
        trait = trait[: trait.index("\n}\n") + 3].replace("pub trait Controller:", "pub(crate) trait Original:").replace("[`Controller::", "[`Original::")
        edit(src / "lib.rs", ("mod unlimited;\n", f"mod unlimited;\nmod lockstep;\n{modules}"), ("/// A packet the transport just sent.\n", f'#[allow(dead_code, clippy::allow_attributes, reason = "a copy of the public trait")]\n{trait}\n/// A packet the transport just sent.\n'))
        shutil.copyfile(OURS / "lockstep.rs", src / "lockstep.rs")
        shutil.move(src / "pacer/payload.rs", src / "pacer/original.rs")
        edit(src / "pacer/original.rs", ("#[cfg(test)]\nmod test;\n", ""))
        shutil.copyfile(OURS / "pacer.rs", src / "pacer/payload.rs")
        edit(
            src / "bbr3/mod.rs",
            ("    /// equivalent to BBROnInit <https://www.ietf.org/archive/id/draft-ietf-ccwg-bbr-07.html#section-5.2.1>\n    fn new(", NEW + "    /// equivalent to BBROnInit <https://www.ietf.org/archive/id/draft-ietf-ccwg-bbr-07.html#section-5.2.1>\n    fn original("),
            ("pub(crate) struct Bbr3 {\n", "pub(crate) struct Bbr3 {\n    translated: Option<crate::translated::Bbr3>,\n    seen: crate::lockstep::Seen,\n"),
            ("        Self {\n            smss,\n", f"""        #[cfg(feature = "_ablation")]
        let is_ablated = {is_ablated.replace("self", "config")};
        #[cfg(not(feature = "_ablation"))]
        let is_ablated = false;
        let translated = (!is_ablated).then(|| crate::translated::Bbr3::new(config.initial_window, config.rtt_step_down, config.delay_bound, init));
        Self {{
            translated,
            seen: Default::default(),
            smss,
"""),
            ("impl Controller for Bbr3 {", "crate::lockstep::lockstep!(Bbr3);\n\nimpl crate::Original for Bbr3 {"),
            ("            congestion_window: self.window(),", "            congestion_window: self.cwnd,"),
        )
        edit(
            src / "cubic.rs",
            ("impl Cubic {\n    fn new(", "impl Cubic {\n" + NEW + "    fn original("),
            ("pub(crate) struct Cubic {\n", "pub(crate) struct Cubic {\n    translated: Option<crate::translated::Cubic>,\n    seen: crate::lockstep::Seen,\n"),
            ("        Self {\n            state: State {\n", "        Self {\n            translated: Some(crate::translated::Cubic::new(config.initial_window, init)),\n            seen: Default::default(),\n            state: State {\n"),
            ("impl Controller for Cubic {", "crate::lockstep::lockstep!(Cubic);\n\nimpl crate::Original for Cubic {"),
            ("            congestion_window: self.window(),", "            congestion_window: self.state.window,"),
        )
        edit(
            src / "rate.rs",
            ("pub struct Delivery {\n", "pub struct Delivery {\n    pub(crate) translated: crate::translated::Delivery,\n    pub(crate) seen: crate::lockstep::Seen,\n    pub(crate) detached: bool,\n"),
            ("impl Delivery {\n", """impl Delivery {
    fn state(&self) -> String {
        format!("{:?}", (self.delivered, self.lost, self.app_limited, self.delivered_time, self.first_send_time))
    }

    pub(crate) fn is_changed(&self) -> bool {
        self.detached || self.seen.is_other(|| self.state()) || (cfg!(test) && self.seen.is_empty() && self.state() != Self::default().state())
    }

    pub(crate) fn start(&mut self) {
        self.detached = self.is_changed();
    }

    #[track_caller]
    pub(crate) fn end(&mut self) {
        let mut seen = std::mem::take(&mut self.seen);
        seen.update(|| self.state());
        self.seen = seen;
        if self.detached {
            return;
        }
        let it = &self.translated;
        assert_eq!(
            (self.delivered, self.lost, self.app_limited != 0, self.delivered_time, self.first_send_time),
            (it.delivered(), it.lost(), it.is_app_limited(), it.delivered_time(), it.first_send_time()),
            "lockstep: moq's counters and then the translation's"
        );
    }

    pub(crate) fn translated(&self) -> &crate::api::Delivery {
        self.translated.translated()
    }

    pub(crate) fn translated_mut(&mut self) -> &mut crate::api::Delivery {
        self.translated.translated_mut()
    }

"""),
            ("        Packet {\n            delivered: self.delivered,", "        let translated = self.translated.on_sent(sent);\n        let packet = Packet {\n            delivered: self.delivered,"),
            ("    pub fn on_sent(&mut self, sent: Sent) -> Packet {\n", "    pub fn on_sent(&mut self, sent: Sent) -> Packet {\n        self.start();\n"),
            ("    pub fn on_ack(&mut self, ack: &Ack<'_>) {\n", "    pub fn on_ack(&mut self, ack: &Ack<'_>) {\n        self.start();\n"),
            ("    pub fn on_loss(&mut self, loss: &Loss<'_>) {\n", "    pub fn on_loss(&mut self, loss: &Loss<'_>) {\n        self.start();\n"),
            ("    pub fn mark_app_limited(&mut self, in_flight: u64) {\n", "    pub fn mark_app_limited(&mut self, in_flight: u64) {\n        self.start();\n"),
            ("""            #[cfg(feature = "lab")]
            probe_cluster: None,
        }
    }

    /// equivalent to UpdateRateSample's counting""", """            #[cfg(feature = "lab")]
            probe_cluster: None,
        };
        if !self.detached {
            assert_eq!(format!("{packet:?}"), format!("{translated:?}"), "lockstep: a stamp");
        }
        self.end();
        packet
    }

    /// equivalent to UpdateRateSample's counting"""),
            ("            self.first_send_time = Some(newest.sent);\n        }\n", "            self.first_send_time = Some(newest.sent);\n        }\n        self.translated.on_ack(ack);\n        self.end();\n"),
            ("            self.lost = self.lost.saturating_add(u64::from(lost.bytes));\n        }\n", "            self.lost = self.lost.saturating_add(u64::from(lost.bytes));\n        }\n        self.translated.on_loss(loss);\n        self.end();\n"),
            ("        self.app_limited = self.delivered.saturating_add(in_flight).max(1);\n", "        self.app_limited = self.delivered.saturating_add(in_flight).max(1);\n        self.translated.mark_app_limited(in_flight);\n        self.end();\n"),
        )


main()
