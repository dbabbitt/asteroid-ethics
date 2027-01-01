//! Questions to the records: `ae records <question>`.

use crate::{check, decisions, premises, result, results, Id, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub const HELP: &str = "ae records <question>: what the project holds, as data (rust/records)
  show 407        a premise, or a result with what it rests on, what rests on it and what changed it
  without R33     what goes if a premise or a result is given up, and by which step
  named 407       who else names a premise or a result: criticisms, open questions, literature, decisions
  reread          amendments after which older results that name what was changed haven't been gone through
  reread 479      which these are, for one amendment
  limits          results with a check whose full text doesn't say what the check can't see
  review          what was chosen by Claude and waits for the author
  idle            premises that no result uses, and results that nothing later names
  overlap         results that may say the same twice: one title, one theorem, or one ground
  check           what is wrong with the records, or differs between them and the pages
  write           print the pages again from the records
";

fn line(r: &Result) -> String {
    let says = if r.title.is_empty() { r.says.chars().take(90).collect() } else { r.title.to_string() };
    format!("  #{:<4} {says}\n", r.n)
}

fn lines(ns: impl IntoIterator<Item = u32>) -> String {
    ns.into_iter().filter_map(result).map(line).collect()
}

fn premise(s: &str) -> Option<Id> {
    Id::EACH.iter().copied().find(|p| p.printed() == s || format!("{p:?}") == s)
}

/// What goes without that premise or result: what uses it, and then what takes one of those as given. Each with what it lost.
pub fn without(premise: Option<Id>, n: Option<u32>) -> BTreeMap<u32, String> {
    let mut gone: BTreeMap<u32, String> = BTreeMap::new();
    loop {
        let more: Vec<(u32, String)> = (results().filter(|r| !gone.contains_key(&r.n)))
            .filter_map(|r| {
                let by = premise.filter(|p| r.rests.contains(p)).map(|p| p.printed().to_string());
                by.or_else(|| r.on.iter().find(|k| gone.contains_key(k) || n == Some(**k)).map(|k| format!("#{k}"))).map(|by| (r.n, by))
            })
            .collect();
        if more.is_empty() {
            return gone;
        }
        gone.extend(more);
    }
}

/// Two results that may say the same, with why one might think so.
pub fn overlaps() -> Vec<(u32, u32, String)> {
    let all: Vec<&Result> = results().collect();
    let mut found = vec![];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if !a.title.is_empty() && a.title.eq_ignore_ascii_case(b.title) {
                found.push((a.n, b.n, "one title".into()));
            }
            let space = |r| check::spaces(r).into_iter().collect::<BTreeSet<_>>();
            let shared: Vec<&str> = a.lean.iter().filter(|l| b.lean.contains(l) && (space(a) == space(b) || !space(a).is_disjoint(&space(b)))).copied().collect();
            if !shared.is_empty() {
                found.push((a.n, b.n, format!("shown by the same theorem: {}", shared.join(", "))));
            }
            // one set of premises, neither names the other, and most of what they speak of is the same
            let (x, y): (BTreeSet<_>, BTreeSet<_>) = (a.see.iter().collect(), b.see.iter().collect());
            let both = x.intersection(&y).count();
            if a.rests.len() > 2 && a.rests == b.rests && !b.names(a.n) && both > 3 && both * 2 > x.union(&y).count() {
                found.push((a.n, b.n, format!("the same {} premises, and {both} results in common", a.rests.len())));
            }
        }
    }
    found
}

fn show(what: &str) -> Option<String> {
    let mut out = String::new();
    if let Some(id) = premise(what) {
        let p = premises::ALL.iter().find(|p| p.id == id)?;
        let users: Vec<u32> = results().filter(|r| r.rests.contains(&id)).map(|r| r.n).collect();
        let _ = write!(out, "{}: {}\n{}\n\nused by {}:\n{}", id.printed(), p.says, p.status, users.len(), lines(users));
        return Some(out);
    }
    let n: u32 = what.trim_start_matches('#').parse().ok()?;
    let r = result(n)?;
    let _ = writeln!(out, "{}\n{}\n", line(r).trim(), r.says);
    let _ = writeln!(out, "standing: {:?}{}", r.standing, if r.waits() { " (waits for the author)" } else { "" });
    let _ = writeln!(out, "rests on: {} {}", r.rests.iter().map(|p| p.printed()).collect::<Vec<_>>().join(", "), r.rests_in);
    let _ = writeln!(out, "shown by: {} {}", r.lean.join(", "), r.shown);
    for d in decisions::ALL.iter().filter(|d| d.n() == n) {
        let _ = writeln!(out, "decision #{} ({:?}, {:?}, {:?}): {}", d.of, d.is, d.weight, d.serves, d.short);
        if let Some(o) = crate::one::rule_of(&format!("#{}", d.of)) {
            let _ = writeln!(out, "  a case of one rule with {}: {}", o.of.iter().filter(|x| x[1..] != *d.of).copied().collect::<Vec<_>>().join(", "), o.says);
        }
    }
    for (head, ns) in [
        ("takes as given", r.on.to_vec()),
        ("speaks of", r.see.to_vec()),
        ("changed", r.amends.to_vec()),
        ("was changed by", r.amended_by().collect()),
        ("is taken as given by", results().filter(|k| k.on.contains(&n)).map(|k| k.n).collect()),
        ("is spoken of by", results().filter(|k| k.see.contains(&n)).map(|k| k.n).collect()),
    ] {
        if !ns.is_empty() {
            let _ = write!(out, "{head}:\n{}", lines(ns));
        }
    }
    Some(out)
}

/// The answer, or nothing if there is no such question here (`check` and `write` need the pages, and are asked by `ae`).
pub fn answer(args: &[String]) -> Option<String> {
    let mut out = String::new();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["show", what] => return show(what),
        ["without", what] => {
            let n = what.trim_start_matches('#').parse::<u32>().ok();
            let id = premise(what);
            if id.is_none() && n.and_then(result).is_none() {
                return None;
            }
            let gone = without(id, n);
            let _ = writeln!(out, "{} of {} results use {what}, or take one as given that does:", gone.len(), results().count());
            for (n, by) in gone {
                let _ = writeln!(out, "{}  by {by}", line(result(n)?).trim_end());
            }
        }
        ["named", what] => {
            let n = what.trim_start_matches('#').parse::<u32>().ok().filter(|n| result(*n).is_some());
            let id = premise(what);
            if n.is_none() && id.is_none() {
                return None;
            }
            for (place, text) in check::texts() {
                if n.is_some_and(|n| check::numbers(&text).contains(&n)) || id.is_some_and(|id| check::ids(&text).contains(&id)) {
                    let _ = writeln!(out, "  {place}: {}", text.chars().take(110).collect::<String>());
                }
            }
        }
        ["reread"] => {
            let (mut all, mut of) = (0, 0);
            for r in results().filter(|r| !r.amends.is_empty()) {
                let left = check::unread(r);
                if !left.is_empty() {
                    all += left.len();
                    of += 1;
                    let _ = writeln!(out, "{}  changed {:?}; not gone through: {}", line(r).trim_end(), r.amends, left.len());
                }
            }
            let _ = writeln!(out, "{of} amendments, {all} times an older result that names what was changed. From #{} on a test asks for it.", check::READ_AGAIN_SINCE);
        }
        ["reread", n] => {
            let r = result(n.trim_start_matches('#').parse().ok()?)?;
            let _ = write!(out, "#{} changed {:?}. These name one of them, and nobody has said whether they stand:\n{}", r.n, r.amends, lines(check::unread(r)));
        }
        ["limits"] => out = lines(results().filter(|r| !r.full.is_empty() && r.shown.contains("`ae ") && !crate::texts::names_limits(r.n)).map(|r| r.n)),
        ["review"] => out = lines(results().filter(|r| r.waits()).map(|r| r.n)),
        ["idle"] => {
            let _ = writeln!(out, "premises that no result uses:");
            for p in premises::ALL.iter().filter(|p| results().all(|r| !r.rests.contains(&p.id))) {
                let _ = writeln!(out, "  {:<4} {}", p.id.printed(), p.says.chars().take(100).collect::<String>());
            }
            let named: BTreeSet<u32> = results().flat_map(|r| r.on.iter().chain(r.see).chain(r.amends).copied()).collect();
            let _ = write!(out, "results that no other names:\n{}", lines(results().map(|r| r.n).filter(|n| !named.contains(n))));
        }
        ["overlap"] => {
            for (a, b, why) in overlaps() {
                let _ = write!(out, "{why}\n{}", lines([a, b]));
            }
        }
        _ => return None,
    }
    Some(out)
}
