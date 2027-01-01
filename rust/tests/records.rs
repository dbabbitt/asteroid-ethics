//! The records (rust/records) are the source, and the pages are printed from them.

#[test]
fn the_records_hold_together() {
    let bad = ae::records::faults();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Whoever changes a table in one of these pages changes the record instead, and then runs `ae records write`.
#[test]
fn the_pages_are_printed_from_the_records() {
    let bad = ae::records::drifted();
    assert!(bad.is_empty(), "change rust/records and run `ae records write`:\n{}", bad.join("\n"));
}

/// Whatever is said to be checked by `ae justify second` has a check there under its number, or says in which other one it is.
#[test]
fn every_check_that_a_result_names_is_run() {
    let run = std::fs::read_to_string(format!("{}/justify/tests/golden/justify_second.txt", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let run_for = |n: u32| run.contains(&format!("#{n} ")) || run.contains(&format!("#{n},"));
    let missing: Vec<u32> = ae_records::results().filter(|r| r.shown.contains("E `ae justify second`") && !run_for(r.n) && !ae_records::check::numbers(r.shown).into_iter().any(run_for)).map(|r| r.n).collect();
    assert!(missing.is_empty(), "no check in `ae justify second`: {missing:?}");
}
