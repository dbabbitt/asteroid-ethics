//! `ae records`: questions to the records (rust/records), and the pages that are printed from them.

use ae_records::{ask, check, pages};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// What is wrong with the records by themselves.
pub fn faults() -> Vec<String> {
    let lean = std::fs::read_to_string(root().join("lean/Justify.lean")).expect("the proofs");
    let mut bad = check::all(&lean, &|page| std::fs::read_to_string(root().join(format!("docs/results/{page}.md"))).ok());
    bad.extend(ae_justify::second::rules_side_by_side().err());
    bad
}

/// A page with each number before one of these words as it should be ("2423 theorems").
fn counted(page: &str, counts: &[(&str, usize)]) -> String {
    let mut new = page.to_string();
    for (word, n) in counts {
        let parts: Vec<&str> = new.split(word).collect();
        let (last, heads) = parts.split_last().expect("a part");
        let heads: Vec<String> = heads.iter().map(|h| {
            let stem = h.trim_end_matches(|c: char| c.is_ascii_digit());
            if stem.len() == h.len() || stem.ends_with([',', '.']) { h.to_string() } else { format!("{stem}{n}") }
        }).collect();
        new = heads.into_iter().map(|h| h + word).collect::<String>() + last;
    }
    new
}

/// How many theorems and results there are, in every page that says so: nobody has to copy them by hand.
fn counts() -> Vec<(String, String, String)> {
    let lean = std::fs::read_to_string(root().join("lean/Justify.lean")).expect("the proofs");
    let theorems = lean.lines().filter(|l| l.starts_with("theorem ") || l.starts_with("private theorem ")).count();
    let results = ae_records::results().count();
    (["README.md", "docs/review-guide.md", "docs/assurance.md", "docs/tour.md"].iter().map(|path| {
        let old = std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let new = counted(&old, &[(" theorems", theorems), (" results, each", results)]);
        (path.to_string(), old, new)
    }))
    .collect()
}

/// Every page that is printed from the records, as it is and as it should be.
pub fn printed() -> Vec<(&'static str, String, Result<String, String>)> {
    (pages::PAGES.iter().chain(&ae_justify::second::pages::PAGES).map(|(path, print)| {
        let old = std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let new = print(&old);
        (*path, old, new)
    }))
    .collect()
}

/// Where a page says something else than the records.
pub fn drifted() -> Vec<String> {
    (printed().into_iter().filter_map(|(path, old, new)| match new {
        Ok(new) => pages::first_difference(&old, &new).map(|d| format!("{path}, {d}")),
        Err(e) => Some(format!("{path}: {e}")),
    }))
    .collect()
}

pub fn cli(args: &[String]) -> Result<String, String> {
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["check"] => {
            let (faults, drifted) = (faults(), drifted());
            if faults.is_empty() && drifted.is_empty() {
                return Ok(format!("{} results and {} decisions hold together, and the pages say what they say\n", ae_records::results().count(), ae_records::decisions::ALL.len()));
            }
            Err(faults.into_iter().chain(drifted).collect::<Vec<_>>().join("\n"))
        }
        ["write"] => {
            let mut out = String::new();
            for (path, old, new) in printed() {
                let new = new.map_err(|e| format!("{path}: {e}"))?;
                if new != old {
                    std::fs::write(root().join(path), new).map_err(|e| format!("{path}: {e}"))?;
                    out += &format!("{path} written\n");
                }
            }
            for (path, old, new) in counts() {
                if new != old {
                    std::fs::write(root().join(&path), new).map_err(|e| format!("{path}: {e}"))?;
                    out += &format!("{path} counted\n");
                }
            }
            Ok(if out.is_empty() { "nothing to write: the pages say what the records say\n".into() } else { out })
        }
        ["overlap"] => {
            Ok(format!("results:\n{}\n{}", ask::answer(args).unwrap_or_default(), ae_justify::second::rules_side_by_side()?))
        }
        _ => ask::answer(args).ok_or_else(|| ask::HELP.to_string()),
    }
}
