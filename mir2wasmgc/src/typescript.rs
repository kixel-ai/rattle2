//! The checked caller-facing declarations for a WasmGC package.

use crate::describe::Description;

pub fn generate(description: &Description) -> Result<String, String> {
    let value = serde_json::to_value(description).map_err(|error| error.to_string())?;
    snek_ffi::typescript::generate(&value)
}
