//! Ten questions for a new case, in the order in which to ask them (#504), and what the decisions we have say to them. docs/priorities.md is the page.
//!
//! Each question speaks only if the case has what it asks about, and otherwise leaves it to the next. They were found by reading the decisions, so that they agree with most of them is no evidence for either. What counts is where they part.

use super::*;
use super::decided::{decided, worlds, Kind, F};
use std::collections::BTreeMap;

/// What is known of a case: whether a fact holds, or nothing if it wasn't asked.
struct Case<'a>(&'a dyn Fn(F) -> Option<bool>);

impl Case<'_> {
    fn any(&self, facts: &[F]) -> bool {
        facts.iter().any(|&f| self.0(f) == Some(true))
    }
    fn not(&self, facts: &[F]) -> bool {
        facts.iter().any(|&f| self.0(f) == Some(false))
    }
    fn asked(&self, f: F) -> bool {
        self.0(f).is_some()
    }
    /// All of what is asked about its part, or none of it; nothing if none is asked.
    fn part(&self, kind: Kind) -> Option<(bool, bool)> {
        let of = [F::did, F::wrong, F::going, F::saw, F::could, F::avert, F::over].into_iter().chain((kind == Kind::Owes).then_some(F::keeps));
        let said: Vec<bool> = of.filter_map(|f| self.0(f)).collect();
        (!said.is_empty()).then(|| (said.iter().all(|&s| s), said.iter().all(|&s| !s)))
    }
}

type Question = (&'static str, fn(Kind, &Case) -> Option<bool>);

/// The questions. The answer is whether it goes against *it*, as in `decided.rs`.
const QUESTIONS: [Question; 10] = [
    ("Would it be made to act?", |k, _| (k == Kind::Made).then_some(false)),
    ("Does it surely cost it nothing, or can it have the thing back when it wants it?", |_, c| (c.any(&[F::idle]) && c.any(&[F::o_back, F::sure])).then_some(true)),
    ("Would it lose its life or its voice, and the other wouldn't?", |k, c| (matches!(k, Kind::Goes | Kind::Force) && c.any(&[F::grave]) && !c.any(&[F::o_grave])).then_some(false)),
    ("Did it let go of it, or agree?", |_, c| c.any(&[F::let_go, F::agreed]).then_some(true)),
    ("Did the other bring it on itself: agree, know, or choose the last step?", |k, c| {
        let word = c.any(&[F::o_agreed, F::o_knew]) && (k == Kind::Force || !c.any(&[F::wrong, F::over]));
        ((c.any(&[F::o_part]) && !c.any(&[F::meant])) || word).then_some(false)
    }),
    ("Does something milder do, or is it shown to be over?", |k, c| {
        let milder = c.any(&[F::less]) && ((k == Kind::Force && !c.not(&[F::sure])) || (k == Kind::Goes && c.any(&[F::grave])));
        (milder || (matches!(k, Kind::Force | Kind::Owes) && c.any(&[F::shown]))).then_some(false)
    }),
    ("Is there somebody who answers for it first, and can?", |_, c| (c.any(&[F::can_pay]) || (c.any(&[F::third]) && !c.any(&[F::did, F::wrong, F::saw, F::o_grave, F::sure]) && !c.not(&[F::can_pay]))).then_some(false)),
    ("Did it have every part in it that is asked about?", |k, c| {
        let open = c.asked(F::sure) || c.not(&[F::o_grave, F::o_paid, F::o_first, F::spare, F::shown, F::idle]) || c.any(&[F::o_paid, F::first, F::third, F::o_part, F::less]);
        let act = k != Kind::Goes || c.any(&[F::did, F::wrong, F::over, F::avert, F::going]);
        (k != Kind::Say && c.part(k).is_some_and(|p| p.0) && !open && act).then_some(true)
    }),
    ("Did it have none?", |k, c| {
        let open = c.not(&[F::shown, F::o_agreed]) || c.any(&[F::sure, F::showed, F::o_grave, F::agreed, F::says_no, F::keeps]);
        (matches!(k, Kind::Owes | Kind::Force) && c.part(k).is_some_and(|p| p.1) && !open).then_some(false)
    }),
    ("Is that on which it turns in doubt, by nobody's wrong?", |_, c| (c.not(&[F::sure]) && !c.asked(F::less) && !c.any(&[F::wrong, F::undo, F::did, F::o_back])).then_some(false)),
];

/// The ten questions put to every scenario of every decision (#504). Counted: in how many somebody speaks; how often each does, first or at all, and says otherwise than the decision; where two that disagree both speak, which of them the decision goes with; and what the decisions say where none speaks.
pub(super) fn priorities() -> Check {
    read().map(|r| r.1)
}

/// What docs/priorities.md says, in parts, and in how many cases it was tried.
pub(super) fn read() -> Result<(Vec<String>, u64), String> {
    let mut cases = 0u64;
    // for each question: speaks first, and then says otherwise
    let mut each = [[0u32; 2]; 10];
    let mut pairs: BTreeMap<(usize, usize), [u32; 2]> = Default::default();
    let mut against: Vec<(&str, usize, u32)> = vec![];
    // where none speaks: it doesn't go against it, or it does
    let mut silent = [0u32; 2];
    for d in decided() {
        for (k, w) in worlds(d.facts) {
            cases += 1;
            let ours = (d.ours)(&w);
            let holds = |f: F| d.facts.iter().position(|&g| g == f).map(|i| k >> i & 1 == 1);
            let say: Vec<(usize, bool)> = QUESTIONS.iter().enumerate().filter_map(|(i, q)| (q.1)(d.kind, &Case(&holds)).map(|a| (i, a))).collect();
            let Some(&(first, answer)) = say.first() else {
                silent[usize::from(ours)] += 1;
                continue;
            };
            each[first][0] += 1;
            if answer != ours {
                each[first][1] += 1;
                match against.last_mut() {
                    Some(a) if a.0 == d.of && a.1 == first => a.2 += 1,
                    _ => against.push((d.of, first, 1)),
                }
            }
            for &(later, other) in say.iter().filter(|s| s.1 != answer) {
                pairs.entry((first, later)).or_default()[usize::from(other == ours)] += 1;
            }
        }
    }
    let spoken: u32 = each.iter().map(|e| e[0]).sum();
    let mut page = vec!["== count".to_string(), format!("{spoken} of {cases}"), format!("{} for it and {} against it", silent[0], silent[1]), "== questions".into()];
    page.extend(QUESTIONS.iter().zip(each).zip(notes::SO).enumerate().map(|(i, ((q, e), so))| format!("| {} | {} | {} | {} | {} | {} |", i + 1, q.0, e[0], e[1], so.0, so.1)));
    page.push("== order".into());
    page.extend(pairs.iter().map(|((a, b), n)| format!("| {} before {} | {} | {} |", a + 1, b + 1, n[0], n[1])));
    page.push("== otherwise".into());
    for a in &against {
        let why = notes::OTHERWISE.iter().find(|n| (n.0, n.1) == (a.0, a.1 + 1)).ok_or(format!("{} says otherwise than question {}: add the reason to `OTHERWISE` in notes.rs", a.0, a.1 + 1))?;
        page.push(format!("| {} | {} | {} | {} |", a.0, a.1 + 1, a.2, why.2));
    }
    if let Some(n) = notes::OTHERWISE.iter().find(|n| !against.iter().any(|a| (n.0, n.1) == (a.0, a.1 + 1))) {
        return Err(format!("{} goes with question {} by now: take it out of `OTHERWISE`", n.0, n.1));
    }
    Ok((page, cases))
}
