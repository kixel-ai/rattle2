use crate::Host;
use anyhow::{Result, bail};
use snek::plan::{Plan, StepId};
use snek::session::Outputs;
use std::collections::BTreeMap;

pub fn go(
    _host: &Host,
    _plan: &Plan,
    _jobs: usize,
    _folders: &BTreeMap<String, String>,
) -> Result<BTreeMap<StepId, Outputs>> {
    bail!("measurement support requires the `rs` feature")
}
