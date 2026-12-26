//! Compares the translation with the answers of Rattle's interpreter, which `just mir` wrote, and those of moq's own `moq-archive`, which
//! `just record` did.

const CASES: &str = include_str!("../../../rattle/moq_archive_objects/mir/cases.txt");

record::agree! { CASES, moq_archive: written_cases retained_cases tracks_cases keys_cases folded_cases tables_cases indexes_cases writes_cases loads_cases cuts_cases }
