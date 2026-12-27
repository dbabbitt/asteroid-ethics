//! How a report is compared with the golden file that pins it: shared by the golden tests of both packages (`#[path]`).
//! Lines with equal counts may come in any order.
//!   cargo test --release                     # quick files
//!   AE_GOLDEN_ALL=1 cargo test --release     # every file
//!   AE_GOLDEN_ONLY=substr                    # only files whose name contains substr
//! New files: `ae write-golden .` writes those not yet there.

use std::fs;
use std::path::Path;

/// Lines in order, except that runs of count lines with the same count are sorted.
fn normalise(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut run: Vec<String> = Vec::new();
    let mut run_key = String::new();
    for line in text.lines() {
        let key = line.split_whitespace().next().unwrap_or("").to_string();
        let is_count = line.starts_with("  ") && key.starts_with(|c: char| c.is_ascii_digit());
        if !is_count || key != run_key {
            run.sort();
            out.append(&mut run);
        }
        run_key = if is_count { key } else { String::new() };
        if is_count {
            run.push(line.to_string());
        } else {
            out.push(line.to_string());
        }
    }
    run.sort();
    out.append(&mut run);
    out
}

fn check(name: &str, want: &str, got: &str) -> bool {
    let (w, g) = (normalise(want), normalise(got));
    if w == g {
        return true;
    }
    eprintln!("MISMATCH {name}");
    if let Some((i, (a, b))) = w.iter().zip(g.iter()).enumerate().find(|(_, (a, b))| a != b) {
        eprintln!("  line {i}:\n    want {a}\n    got  {b}");
    }
    if w.len() != g.len() {
        eprintln!("  lines: want {} got {}", w.len(), g.len());
    }
    false
}

/// Compare every selected file of DIR with what `make(name, args)` gives; ARGS come from a first line `# report ARGS` or
/// `# justify ARGS`. `quick(name, args)`: the files checked by default.
pub fn golden(dir: &Path, quick: impl Fn(&str, &str) -> bool, make: impl Fn(&str, &str) -> String) {
    let all = std::env::var("AE_GOLDEN_ALL").is_ok();
    let only = std::env::var("AE_GOLDEN_ONLY").ok();
    let mut names: Vec<String> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert!(!names.is_empty(), "no golden files in {}", dir.display());
    let (mut ok, mut bad, mut skipped) = (0, 0, 0);
    for name in names {
        let want = fs::read_to_string(dir.join(&name)).unwrap();
        let first = want.lines().next().unwrap_or("");
        let args = first.strip_prefix("# report ").or(first.strip_prefix("# justify ")).unwrap_or("").to_string();
        let selected = match &only {
            Some(s) => name.contains(s.as_str()),
            None => all || quick(&name, &args),
        };
        if !selected {
            skipped += 1;
        } else if check(&name, &want, &make(&name, &args)) {
            ok += 1;
        } else {
            bad += 1;
        }
    }
    eprintln!("golden: {ok} identical, {bad} different, {skipped} skipped");
    assert_eq!(bad, 0);
}
