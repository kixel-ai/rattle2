//! What some languages refuse of `rattle/boundary`, beside what none gets.

/// The paths of the functions that `language` has no binding for.
pub fn refused_by(language: &str) -> &'static [&'static str] {
    match language {
        // Each takes a callback.
        "go" => &[
            "boundary::asked",
            "boundary::count_if",
            "boundary::chosen",
            "boundary::piped",
            "boundary::sent",
        ],
        // Two change a plain value in place, and one has a `Result` in an `Option`.
        "python" => &[
            "boundary::asked",
            "boundary::count_if",
            "boundary::chosen",
            "boundary::piped",
            "boundary::sent",
            "boundary::Sample::raise",
            "boundary::Wide::grow",
            "boundary::coded",
        ],
        _ => &[],
    }
}
