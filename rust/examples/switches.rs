//! Which switches of the engine depend on which (../../docs/kernel.md §9.19): every setting alone, and every pair, against the
//! default, by the outcomes each may lead to. `cargo run --release --example switches H --nf 2 --classes 1`; H = 1 takes less than
//! a second and H = 2 about a minute. The engine follows every course of every unit, so a setting has one set of outcomes, and
//! chance plays no part.
//!   one  SETTING  acts or INERT  outcomes new and gone  share of failures
//!   two  A  B     KIND  share of failures  what it would be if the two just added up
//!        (none: neither acts; first-idle, second-idle: it adds nothing to the other; both; NEW-FAIL, NEW-END: a kind of failure or
//!        of ending that neither has alone)
//!   end  KIND     whether the default has it, and the single settings that do
use ae::{ctx::Ctx, outcome::Outcome, params::*, search::run};
use rayon::prelude::*;
use std::collections::*;
type D = BTreeMap<Outcome, u128>;
fn go(p: Params, h: usize) -> Option<D> {
    std::panic::catch_unwind(|| run(&Ctx::new(p), h).0.into_iter().collect()).ok()
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().skip(1).collect();
    let h: usize = a[0].parse().unwrap();
    let words: Vec<String> = a[1..].to_vec();
    let base = Params::parse(&words).0;
    let sw = "nl 1|defence choice|defence hired|surcharge on|disguise speech|disguise author|staged on|preempt first|preempt always|preempt armed|preempt may|burdens instrument|burdens contact|spread on|consequence on|strength 1|strength 3|delay on|wills off|ostracism on|admission on|j3 1|without A8|without K2|without K7|without J3|record violent|record private|prepared on|late on|slips 1|pledge 1|drone 1|drone 2|drones 2|custody begun|custody future|commission on|fiduciary on|custodians anyone|transfer on|price on|estate victim|estate own|killer removed|killer disabled|life off|blows on|showing off|showing feigned";
    let sw: Vec<(String, Vec<String>)> = sw.split('|').map(|s| { let (n, v) = s.split_once(' ').unwrap(); (s.to_string(), vec![format!("--{n}"), v.to_string()]) }).collect();
    let set = |xs: &[usize]| { let mut w = words.clone(); for &x in xs { w.extend(sw[x].1.clone()) } Params::parse(&w).0 };
    let b = go(base, h).unwrap();
    let one: Vec<Option<D>> = (0..sw.len()).into_par_iter().map(|i| go(set(&[i]), h)).collect();
    let share = |d: &D, f: &dyn Fn(&Outcome) -> bool| d.iter().filter(|(o, _)| f(o)).map(|(_, n)| *n as f64).sum::<f64>() / d.values().map(|n| *n as f64).sum::<f64>() + 0.0;
    let bad = |o: &Outcome| o.fails != 0;
    println!("base {} outcomes, fail {:.4}", b.len(), share(&b, &bad));
    for (i, d) in one.iter().enumerate() {
        match d {
            None => println!("one\t{}\tINVALID", sw[i].0),
            Some(d) => println!("one\t{}\t{}\tnew {}\tgone {}\tfail {:.4}", sw[i].0, if *d == b { "INERT" } else { "acts" }, d.keys().filter(|o| !b.contains_key(o)).count(), b.keys().filter(|o| !d.contains_key(o)).count(), share(d, &bad)),
        }
    }
    let pairs: Vec<(usize, usize)> = (0..sw.len()).flat_map(|i| (0..i).map(move |j| (j, i))).filter(|&(j, i)| sw[i].1[0] != sw[j].1[0] || sw[i].1[0] == "--without").collect();
    let two: Vec<_> = pairs.par_iter().with_max_len(1).map(|&(j, i)| (j, i, go(set(&[j, i]), h))).collect();
    for (j, i, d) in two {
        let Some(d) = d else { println!("two\t{}\t{}\tINVALID", sw[j].0, sw[i].0); continue };
        let e = D::new();
        let (x, y) = (one[j].as_ref().unwrap_or(&e), one[i].as_ref().unwrap_or(&e));
        // what the second does given the first: nothing, or something
        let kind = if d == *x && d == *y { "none" } else if d == *x { "second-idle" } else if d == *y { "first-idle" } else {
            let atoms = |m: &D| m.keys().fold(0u16, |a, o| a | o.fails);
            let kinds = |m: &D| m.keys().filter_map(|o| o.success).collect::<BTreeSet<_>>();
            let u: BTreeSet<_> = kinds(x).union(&kinds(y)).copied().collect();
            if atoms(&d) & !(atoms(x) | atoms(y) | atoms(&b)) != 0 { "NEW-FAIL" } else if !kinds(&d).is_subset(&u.union(&kinds(&b)).copied().collect()) { "NEW-END" } else { "both" }
        };
        println!("two\t{}\t{}\t{}\t{:.4}\t{:.4}", sw[j].0, sw[i].0, kind, share(&d, &bad), if x.is_empty() || y.is_empty() { f64::NAN } else { share(x, &bad) + share(y, &bad) - share(&b, &bad) });
    }
    let mut all: Vec<(String, &D)> = one.iter().enumerate().filter_map(|(i, d)| Some((sw[i].0.clone(), d.as_ref()?))).collect();
    all.push(("base".into(), &b));
    let mut ends: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (n, d) in &all {
        let mut k: BTreeSet<String> = d.keys().filter_map(|o| o.success).map(|s| format!("{s:?}")).collect();
        for i in 0..9 { if d.keys().any(|o| o.fails >> i & 1 > 0) { k.insert(format!("FAIL {}", ae::outcome::FAIL_TEXT[i])); } }
        for x in k { ends.entry(x).or_default().push(n.clone()) }
    }
    for (e, v) in ends { println!("end\t{e}\t{}\t{}", if v.contains(&"base".into()) { "in base" } else { "only" }, if v.len() > 14 { format!("{} settings", v.len()) } else { v.join(", ") }); }
}
