//! Rows of (parameters, horizon, outcome, count): the raw material for asking which parameters lead to
//! which end states. Every parameter is a column, every failure atom a 0/1 column, so the rows can be
//! grouped or correlated without parsing text.

use crate::ctx::Ctx;
use crate::outcome::{Outcome, FAIL_TEXT};
use crate::params::{Params, RULES};
use crate::search::run;

/// Every setting with its value, in the order of `Params`: read off its `Debug` form, so that a new one can't be forgotten. The
/// rules that can be off have a column each.
fn settings(p: &Params) -> Vec<(String, String)> {
    let text = format!("{p:?}");
    let inner = text.trim_start_matches("Params { ").trim_end_matches(" }");
    let mut v: Vec<(String, String)> = inner
        .split(", ")
        .map(|s| s.split_once(": ").expect("a setting and its value"))
        .filter(|(k, _)| *k != "rules")
        .map(|(k, v)| (k.to_string(), match v { "true" => "1".into(), "false" => "0".into(), _ => v.to_lowercase() }))
        .collect();
    v.extend(RULES.iter().map(|r| (r.name().to_string(), b(p.rules.has(*r)))));
    v
}

pub fn header() -> String {
    let mut h: Vec<String> = settings(&Params::default()).into_iter().map(|(k, _)| k).collect();
    h.extend(["h", "outcome", "success", "lost", "gap", "mistake"].map(String::from));
    h.extend((0..FAIL_TEXT.len()).map(|i| format!("fail{i}")));
    h.push("count".into());
    h.join("\t")
}

fn b(x: bool) -> String {
    (if x { "1" } else { "0" }).into()
}

pub fn rows(p: &Params, h: usize) -> Vec<String> {
    let (res, _) = run(&Ctx::new(*p), h);
    let mut v: Vec<(Outcome, u128)> = res.into_iter().collect();
    v.sort();
    v.into_iter()
        .map(|(o, n)| {
            let mut cols: Vec<String> = settings(p).into_iter().map(|(_, v)| v).collect();
            cols.push(h.to_string());
            cols.extend([o.render(), o.success.map_or("-".into(), |s| format!("{s:?}")), o.lost.to_string(), b(o.gap), b(o.mistake)]);
            cols.extend((0..FAIL_TEXT.len()).map(|i| b(o.fails & (1 << i) != 0)));
            cols.push(n.to_string());
            cols.join("\t")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each row has a value for each column, and two settings that differ anywhere have different rows.
    #[test]
    fn every_setting_is_a_column() {
        let args = |s: &str| Params::parse(&s.split_whitespace().map(String::from).collect::<Vec<_>>()).0;
        let base = Params { classes: 1, ..Params::default() };
        assert!(rows(&base, 1).iter().all(|r| r.split('\t').count() == header().split('\t').count()));
        for s in ["--nd 2", "--burdens contact", "--strength 3", "--killer removed", "--showing off", "--preempt may", "--price on", "--without J3", "--staged on"] {
            assert_ne!(settings(&args(s)), settings(&Params::default()), "{s}");
        }
    }
}
