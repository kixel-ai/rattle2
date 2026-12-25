//! The runtime that every output has beside it. `runtime/` has its source.

/// Its files, by their paths in the output's folder.
pub fn files(is_debug: bool) -> Vec<(String, String)> {
    let mut files = vec![
        ("rs.ts", include_str!("../runtime/rs.ts")),
        ("rs/debug.ts", include_str!("../runtime/rs/debug.ts")),
        ("rs/float.ts", include_str!("../runtime/rs/float.ts")),
        ("rs/memory.ts", include_str!("../runtime/rs/memory.ts")),
        ("rs/small.ts", include_str!("../runtime/rs/small.ts")),
        ("rs/values.ts", include_str!("../runtime/rs/values.ts")),
        ("rs/wide.ts", include_str!("../runtime/rs/wide.ts")),
    ]
    .into_iter()
    .map(|(name, text)| (name.to_string(), text.to_string()))
    .collect::<Vec<_>>();
    for (_name, text) in &mut files {
        if is_debug {
            *text = text.replace("DEBUG: boolean = false", "DEBUG: boolean = true");
        }
        #[cfg(feature = "planted")]
        {
            *text = crate::planted::runtime(_name, text);
        }
    }
    files
}
