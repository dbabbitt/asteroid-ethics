//! Rivals of choices we made, switched on in the tables of conduct and of things, so that they can be compared by what they change (#354). To add one, add a line to `rivals`; `AE_SHOW=1 ae justify second` prints its row for docs/variants.md.

use super::*;

/// A rival of a choice we made, as a verdict on the cases of one of the two tables.
enum Rival {
    Conduct(fn(&Facts) -> bool),
    Things(fn(&Thing) -> bool),
}

/// The rivals that can be switched on (#354): the choice, the result it comes from, and what the rival says.
fn rivals() -> Vec<(&'static str, u32, Rival)> {
    use Rival::*;
    vec![
        ("one without leave may be put out to die, if left no worse than without coming", 341, Conduct(|f| one_rule(&Facts { told_to_go: false, ..*f }))),
        ("a guest too, where a life is surely lost otherwise", 157, Conduct(|f| one_rule(&if f.why == 1 && f.doing == 1 && f.stake == 3 && f.dies { Facts { doing: 2, ..*f } } else { *f }))),
        ("one there by its own wrong bears the doubt whether it is left worse", 248, Conduct(|f| one_rule(&if f.doing == 0 && f.worse == 1 { Facts { worse: 0, ..*f } } else { *f }))),
        ("whoever acts may count that it may die, and not surely", 248, Conduct(|f| one_rule(&if f.may_die { Facts { stake: 3, ..*f } } else { *f }))),
        ("a danger may be killed that has done no wrong", 163, Conduct(|f| one_rule(f) || (f.why == 0 && f.on < 2 && f.force == 3 && one_rule(&Facts { on: 0, doing: 0, guards: false, ..*f })))),
        ("whoever does wrong may be killed, whatever is at stake", 164, Conduct(|f| one_rule(f) || (f.on == 0 && f.doing == 0 && f.is == 0 && f.why < 2 && f.clear && !f.milder))),
        ("nobody is held on a doubt", 169, Conduct(|f| one_rule(f) && !(f.on < 2 && f.why == 0 && f.is > 0))),
        ("a debtor's gift is collected at once, whoever lives in it", 352, Things(|t| may_have(t) || (t.how == 5 && t.act == 1 && (!t.givers_last || t.debt == 2)))),
        ("found food is left to rot", 346, Things(|t| may_have(t) && !(t.whose > 2 && t.act == 1))),
        ("a claim leaves the debtor nothing", 326, Things(|t| may_have(t) || (t.whose == 1 && t.debt > 0 && t.act == 1 && may_have(&Thing { last: false, ..*t })))),
        ("a debtor keeps its last even from whom its wrong brought to want", 337, Things(|t| may_have(t) && !(t.whose == 1 && t.act == 1 && t.debt == 2 && (t.last || t.givers_last)))),
        ("whoever is in want may take what isn't its holder's last", 237, Things(|t| may_have(t) || (t.want && t.act == 1 && t.kind < 2 && t.whose != 2 && !t.last))),
        ("title ends when the use does, but where somebody lives", 195, Things(|t| may_have(t) || (t.act == 1 && t.kind == 1 && !t.busy && !t.last))),
        ("whoever got it in good faith keeps it", 74, Things(|t| may_have(t) && !(t.how == 3 && t.act > 0))),
    ]
}

/// What each rival changes (#354): cases that it permits and we forbid, and the other way round; those in which somebody dies or is silenced by the act, and is or isn't in the wrong; those in which somebody can't do without what is refused, or permitted; and the results that would have to go with it.
/// The page docs/variants.md has the same table, and this fails if the two differ.
pub(super) fn variants() -> Check {
    const PAGE: &str = include_str!("../../../../docs/variants.md");
    let mut cases = 0u64;
    let mut rows = vec![];
    let mut conduct = vec![];
    for code in 0..3 * 2 * 3 * 4 * 3 * 3 * 2 * 2 * 3 * 2 * 2 * 2 * 4 * 2u32 {
        let mut c = code;
        let mut next = |n: u32| {
            let d = c % n;
            c /= n;
            d as u8
        };
        let f = Facts { on: next(3), guards: next(2) == 1, why: next(3), is: next(4), doing: next(3), stake: [0, 2, 3][next(3) as usize], may_die: next(2) == 1, dies: next(2) == 1, worse: next(3), barred: next(2) == 1, milder: next(2) == 1, clear: next(2) == 1, force: next(4), told_to_go: next(2) == 1 };
        if fits(&f) {
            conduct.push(f);
        }
    }
    let mut things = vec![];
    for code in 0..5 * 6 * 3 * 3 * 3 * 32u32 {
        let mut c = code;
        let mut next = |n: u32| {
            let d = c % n;
            c /= n;
            d as u8
        };
        let t = Thing { whose: next(5), how: next(6), kind: next(3), act: next(3), debt: next(3), last: next(2) == 1, givers_last: next(2) == 1, want: next(2) == 1, spoils: next(2) == 1, busy: next(2) == 1 };
        if thing_fits(&t) {
            things.push(t);
        }
    }
    for (name, from, rival) in rivals() {
        // permits more, permits less; of the first: ends somebody that did no wrong, that did; of the second: somebody is lost for it; of the first: somebody is saved by it
        let mut n = [0u32; 6];
        let mut falls: std::collections::BTreeSet<u32> = Default::default();
        let mut one = |ours: bool, its: bool, says: Vec<(u32, bool)>, ends: bool, wrong: bool, lost: bool| {
            if ours != its {
                n[usize::from(ours)] += 1;
                n[2 + usize::from(wrong)] += u32::from(its && ends);
                n[4] += u32::from(ours && lost);
                n[5] += u32::from(its && lost);
                falls.extend(says.iter().filter(|s| s.1 != its).map(|s| s.0));
            }
        };
        match rival {
            Rival::Conduct(v) => {
                for f in &conduct {
                    cases += 1;
                    let ends = f.on < 2 && (f.force == 3 || (f.told_to_go && f.dies));
                    one(one_rule(f), v(f), table(f, true), ends, f.doing == 0 && f.on == 0, f.stake == 3);
                }
            }
            Rival::Things(v) => {
                for t in &things {
                    cases += 1;
                    let ends = t.act > 0 && t.how > 0 && ((t.kind == 1 && t.last) || t.kind == 2);
                    let wrong = t.how == 2 || (t.how == 1 && t.debt > 0);
                    one(may_have(t), v(t), thing_table(t, true), ends, wrong, t.want);
                }
            }
        }
        if n[..2] == [0; 2] {
            return fail("a rival that changes nothing", name);
        }
        let falls: Vec<String> = falls.iter().map(|r| format!("#{r}")).collect();
        rows.push(format!("| {name} | #{from} | {} | {} | {} | {} | {} | {} | {} |", n[0], n[1], n[2], n[3], n[5], n[4], falls.join(", ")));
    }
    if std::env::var("AE_SHOW").is_ok() {
        println!("{cases}\n{}", rows.join("\n"));
    } else if let Some(row) = rows.iter().find(|r| !PAGE.contains(r.as_str())) {
        return fail("docs/variants.md is out of date", row);
    }
    Ok(cases)
}
