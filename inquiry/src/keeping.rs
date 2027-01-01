//! What it takes to keep to a norm, whatever the norm is; and what every norm that asks anything then has to forbid. See keeping.md.
//!
//! A norm looks at what is so now and at what was so before, and says which of two is right: the one, the other, or both. What it speaks of is either an *act* (to do something or leave it) or what an act *brings about*, which depends on how things are made.
//! To keep a norm is more than to do once what it asks: one does it in every case, and not by luck. So one can keep it if some way of choosing that uses only what one has to go by is right in every case.

/// What can be lost.
const FACULTIES: [(&str, &str); 9] = [
    ("understand", "understand what the norm asks"),
    ("join", "hold the norm and the case together"),
    ("settle", "settle what one does"),
    ("govern", "govern what one acts by"),
    ("foresee", "foresee what one's act brings about"),
    ("tell", "tell what is so"),
    ("remember", "remember what was so"),
    ("speak", "let others know something"),
    ("listen", "take in what others say"),
];

const UNDERSTAND: u32 = 1;
const JOIN: u32 = 1 << 1;
const SETTLE: u32 = 1 << 2;
const GOVERN: u32 = 1 << 3;
const FORESEE: u32 = 1 << 4;
const TELL: u32 = 1 << 5;
const REMEMBER: u32 = 1 << 6;
const SPEAK: u32 = 1 << 7;
const LISTEN: u32 = 1 << 8;
const ALL: u32 = (1 << 9) - 1;

/// What arguing takes: #501 of the main model, and a way in and a way out.
const ARGUES: u32 = UNDERSTAND | JOIN | SETTLE | SPEAK | LISTEN;

/// For each of four cases (now, before) what is right: 1 (to leave it), 2 (to do it), or 3 (either).
#[derive(Clone, Copy, Debug)]
struct Norm {
    right: [u8; 4],
    /// it speaks of what comes of the act, and not of the act
    of_outcomes: bool,
}

fn norms() -> Vec<Norm> {
    (0..162u32).map(|c| Norm { right: [c % 3, c / 3 % 3, c / 9 % 3, c / 27 % 3].map(|v| v as u8 + 1), of_outcomes: c >= 81 }).collect()
}

impl Norm {
    /// One that finds everything right in every case asks nothing.
    fn asks(&self) -> bool {
        self.right.iter().any(|&r| r != 3)
    }
    /// Eight cases: what is so, what was so, and whether an act brings about what it seems to or the contrary.
    fn is_right(&self, case: usize, act: usize) -> bool {
        let got = if self.of_outcomes { act ^ case >> 2 } else { act };
        self.right[case & 3] >> got & 1 == 1
    }
    fn contrary(&self) -> Norm {
        Norm { right: self.right.map(|r| if r == 3 { 3 } else { 3 - r }), ..*self }
    }
}

fn asking() -> Vec<Norm> {
    norms().into_iter().filter(Norm::asks).collect()
}

/// Whether whoever has these faculties can keep this norm.
fn keeps(n: &Norm, has: u32) -> bool {
    if !n.asks() {
        return true;
    }
    // what another settles or moves, or a fault does, may be either
    if has & (SETTLE | GOVERN) != SETTLE | GOVERN {
        return false;
    }
    let seen = |case: usize| {
        if has & JOIN == 0 {
            return 0; // it can go by the norm or by the case, and not by both: by the norm alone it does the same in every case
        }
        (if has & TELL != 0 { case & 1 } else { 0 }) | (if has & REMEMBER != 0 { case & 2 } else { 0 }) | (if has & FORESEE != 0 { case & 4 } else { 0 })
    };
    // whoever doesn't know what is asked does alike whatever is asked; so the same way has to be right by the contrary norm too
    let asked = if has & UNDERSTAND != 0 { vec![*n] } else { vec![*n, n.contrary()] };
    (0..8).all(|view| (0..2).any(|act| (0..8).filter(|&c| seen(c) == view).all(|c| asked.iter().all(|m| m.is_right(c, act)))))
}

/// Whether nothing that the norm forbids comes of one that is tied up, or dead: it leaves everything.
fn still_is_right(n: &Norm) -> bool {
    (0..8).all(|c| n.is_right(c, 0))
}

/// What one may do to another: it takes some of its faculties, or leaves it them all and keeps it still.
enum Done {
    Takes(u32),
    Stills,
}
use Done::{Stills, Takes};

const DONE: [(&str, Done); 15] = [
    ("drug, reset or break its mind", Takes(UNDERSTAND | JOIN | SETTLE)),
    ("keep from it what the norm asks, or let it have only one's word", Takes(UNDERSTAND)),
    ("make it do what another settled", Takes(SETTLE)),
    ("move its body", Takes(GOVERN)),
    ("end it, tie it up or lock it in", Stills),
    ("mislead it on what its act brings about, where it can't check", Takes(FORESEE)),
    ("mislead it on what is so, where it can't check", Takes(TELL)),
    ("erase or forge what it remembers", Takes(REMEMBER)),
    ("gag it", Takes(SPEAK)),
    ("keep others' words from it, when it knows the norm", Takes(LISTEN)),
    ("tell it a lie that it can check", Takes(0)),
    ("refuse to help, feed or teach it", Takes(0)),
    ("take a thing that the norm doesn't ask it to use", Takes(0)),
    ("say that there are no norms", Takes(0)),
    ("leave it alone", Takes(0)),
];

/// Two readings of keeping: nothing wrong comes of one; or it is one's own doing that nothing does.
fn can_still(n: &Norm, done: &Done, own_doing: bool) -> bool {
    match done {
        Takes(f) => keeps(n, ALL & !f),
        Stills => !n.asks() || !own_doing && still_is_right(n),
    }
}

fn forbid(done: &Done, own_doing: bool) -> usize {
    asking().iter().filter(|n| !can_still(n, done, own_doing)).count()
}

/// Force over two moments. One keeps the norm or breaks it at each; the force falls on it at a moment or doesn't, and may end it. A rule says when.
type Force = fn(breaks: [bool; 2], at: usize) -> bool;
const FORCE: [(&str, Force, bool); 5] = [
    ("on whoever keeps the norm", |_, _| true, false),
    ("on whoever breaks it, while it does", |b, t| b[t], false),
    ("on whoever broke it, when that is over", |b, t| t == 1 && b[0], false),
    ("on whoever may break it later", |b, t| t == 0 && b[1], false),
    ("that ends whoever breaks it, while it does", |b, t| b[t], true),
];

const CONDUCT: [[bool; 2]; 4] = [[false, false], [false, true], [true, false], [true, true]];

/// Whether whoever keeps the norm at every moment is free of the force.
fn free_if_always(rule: &(&str, Force, bool)) -> bool {
    (0..2).all(|t| !rule.1([false, false], t))
}

/// Whether one is free of it at every moment at which it keeps the norm, whatever it did before or does later. Whoever was ended isn't.
fn free_whenever(rule: &(&str, Force, bool)) -> bool {
    CONDUCT.iter().all(|b| (0..2).filter(|&t| !b[t]).all(|t| !rule.1(*b, t) && !(rule.2 && (0..t).any(|s| rule.1(*b, s)))))
}

/// How one comes to know what is asked. Somebody says what it is, and may be wrong; and there is a ground, which shows whether what was said is so. Four ways things may be.
/// Whoever does as it is told goes by the word alone; one may also see the ground alone, or both and only one at a time, or both together.
const KNOWS: [(&str, [bool; 2], bool); 4] = [
    ("does as it is told, and can see no ground", [true, false], false),
    ("sees the ground, and not what was said", [false, true], false),
    ("sees both, and can't hold them together", [true, true], false),
    ("holds what was said against the ground", [true, true], true),
];

/// In how many of the four ways somebody does what is in fact asked, by the best way of choosing that it has.
fn knows(sees: [bool; 2], together: bool) -> usize {
    let ways = [[false, false], [false, true], [true, false], [true, true]]; // what was said, and whether the ground bears it out
    let best = |view: &dyn Fn([bool; 2]) -> usize| (0..16u32).map(|way| ways.iter().filter(|w| (way >> view(**w) & 1 == 1) == (w[0] == w[1])).count()).max().unwrap();
    let word = |w: [bool; 2]| if sees[0] { usize::from(w[0]) } else { 0 };
    let ground = |w: [bool; 2]| if sees[1] { usize::from(w[1]) } else { 0 };
    if together { best(&|w| word(w) + 2 * ground(w)) } else { best(&word).max(best(&ground)) }
}

/// Who made somebody unable, and which rule says what becomes of what was asked of it. Counted over whether it owed somebody an act or had only to hold back:
/// it is rid of what it owes by its own doing or its own asking; somebody loses what it was owed, by a third one's act, and nobody owes it instead; and the one that was made unable, and hadn't asked for it, has nothing against who did it.
const UNABLE: [&str; 4] = ["excused, whoever did it", "excused, unless it did it or asked for it", "the same, and who did it owes in its place", "nobody may do it (the premise)"];

fn unable(rule: usize) -> [u32; 3] {
    let mut bad = [0; 3];
    for who in 0..4 {
        // 0: itself; 1: a friend that it asked; 2: somebody unasked; 3: a storm
        for owes_act in [false, true] {
            let (own, by_other) = (who < 2, who == 1 || who == 2);
            let still_owes = rule > 0 && own;
            let other_owes = rule >= 2 && by_other;
            bad[0] += u32::from(owes_act && own && !still_owes);
            bad[1] += u32::from(owes_act && by_other && !still_owes && !other_owes);
            bad[2] += u32::from(who == 2 && rule < 3);
        }
    }
    bad
}

fn list(m: u32) -> String {
    (0..9).filter(|i| m >> i & 1 == 1).map(|i| FACULTIES[i].0).collect::<Vec<_>>().join(", ")
}

pub fn report() -> String {
    let all = asking().len();
    let lost: Vec<usize> = (0..9).map(|i| forbid(&Takes(1 << i), true)).collect();
    let mask = |f: fn(usize, usize) -> bool| (0..9).filter(|&i| f(lost[i], all)).fold(0, |m, i| m | 1 << i);
    let (every, some) = (mask(|n, all| n == all), mask(|n, all| n > 0 && n < all));
    let mut o = format!("{all} norms that ask something: half speak of acts, half of what comes of them\n\nHow many can't be kept by one that isn't able to\n");
    for (i, (_, says)) in FACULTIES.iter().enumerate() {
        o += &format!("  {says:<38} {:>3}  {}\n", lost[i], if lost[i] == all { "every one" } else if lost[i] == 0 { "none" } else { "those that turn on it" });
    }
    o += &format!("\nBeside arguing\n  every norm takes             {}\n  some take besides            {}\n  arguing takes                {}\n", list(every), list(some), list(ARGUES));
    o += &format!("  both                         {}\n  every norm, and not arguing  {}\n  arguing, and no norm         {}\n", list(every & ARGUES), list(every & !ARGUES), list(ARGUES & !every & !some));
    o += "\nIn how many of four ways somebody does what is in fact asked\n";
    for (says, sees, together) in KNOWS {
        o += &format!("  {says:<44} {}\n", knows(sees, together));
    }
    o += "\nHow many can't let others do this to whoever they ask something of\n                                                                      nothing wrong   its own\n                                                                      comes of it     doing\n";
    for (says, done) in &DONE {
        o += &format!("  {says:<66}  {:>3}            {:>3}\n", forbid(done, false), forbid(done, true));
    }
    o += "\nForce, and whether whoever keeps the norm is free of it\n                                                if it always did   whenever it does\n";
    let yes = |b| if b { "yes" } else { "no" };
    for rule in &FORCE {
        o += &format!("  {:<46}  {:<17}  {}\n", rule.0, yes(free_if_always(rule)), yes(free_whenever(rule)));
    }
    o += "\nWhat becomes of what was asked of somebody that was made unable\n                                                  rid of it by     another loses    it has nothing\n                                                  its own doing    what it was owed against who did it\n";
    for (i, says) in UNABLE.iter().enumerate() {
        let b = unable(i);
        o += &format!("  {says:<46}  {:<15}  {:<15}  {}\n", b[0], b[1], b[2]);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_has_everything_can_keep_every_norm() {
        assert_eq!(asking().len(), 160);
        assert!(norms().iter().all(|n| keeps(n, ALL)));
    }

    #[test]
    fn three_are_needed_whatever_is_asked() {
        for i in 0..9 {
            assert_eq!(forbid(&Takes(1 << i), true) == 160, [UNDERSTAND, SETTLE, GOVERN].contains(&(1 << i)));
        }
        // and they are enough for some norm: to do the same whatever the case is
        assert!(asking().iter().any(|n| keeps(n, UNDERSTAND | SETTLE | GOVERN)));
    }

    #[test]
    fn the_rest_is_needed_where_the_norm_turns_on_it() {
        for n in asking() {
            let apart = |bit: usize| (0..4).any(|c| n.right[c] & n.right[c ^ 1 << bit] == 0);
            assert_eq!(!keeps(&n, ALL & !TELL), apart(0));
            assert_eq!(!keeps(&n, ALL & !REMEMBER), apart(1));
            assert_eq!(!keeps(&n, ALL & !FORESEE), n.of_outcomes);
            assert!(keeps(&n, ALL & !(SPEAK | LISTEN)));
        }
    }

    #[test]
    fn to_lose_more_never_helps() {
        for n in asking() {
            for has in 0..=ALL {
                assert!((0..9).all(|i| !keeps(&n, has) || keeps(&n, has | 1 << i)));
            }
        }
    }

    #[test]
    fn neither_arguing_nor_keeping_holds_the_other() {
        assert!(!asking().iter().any(|n| keeps(n, ARGUES)));
        assert!(asking().iter().all(|n| keeps(n, ALL & !(SPEAK | LISTEN))));
    }

    #[test]
    fn only_bare_prohibitions_are_kept_by_the_dead() {
        for n in asking() {
            assert_eq!(still_is_right(&n), !n.of_outcomes && n.right.iter().all(|r| r & 1 == 1));
        }
        assert_eq!(forbid(&Stills, false), 145);
    }

    #[test]
    fn what_asks_nothing_lets_everything_be_done() {
        let n = Norm { right: [3; 4], of_outcomes: false };
        assert!(DONE.iter().all(|(_, d)| can_still(&n, d, true)));
    }

    #[test]
    fn only_stopping_leaves_everybody_able_at_every_moment() {
        let whenever: Vec<usize> = (0..5).filter(|&i| free_whenever(&FORCE[i])).collect();
        assert_eq!(whenever, [1]);
    }

    #[test]
    fn only_who_can_hold_a_word_against_its_ground_does_what_is_asked() {
        assert_eq!(KNOWS.map(|(_, s, t)| knows(s, t)), [2, 2, 2, 4]);
    }

    #[test]
    fn mended_the_rival_is_left_with_one_fault() {
        assert_eq!([0, 1, 2, 3].map(unable), [[2, 2, 2], [0, 1, 2], [0, 0, 2], [0, 0, 0]]);
    }

    #[test]
    fn the_page_shows_the_report() {
        assert!(include_str!("../keeping.md").contains(&report()), "keeping.md doesn't hold the current report");
    }
}
