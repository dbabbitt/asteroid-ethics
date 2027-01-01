//! What docs/criticisms.md says that the model permits, asked of the two joint tables: things (#352) and conduct (#248).
//! A test prints none of it from memory: each line stands on the page with the answer that the program gives.

use super::tables::{fits, may_have, one_rule, thing_fits, Facts, Thing};
use super::terms::*;

/// A loaf that its holder has in its own right and is using, asked for by one that is owed nothing.
const LOAF: Thing = Thing { whose: Whose::Holders, how: How::InOwnRight, kind: Sort::Loaf, act: Act::Have, debt: Debt::Nothing, last: false, givers_last: false, want: false, spoils: false, busy: true };
/// A robot that is surely about to take a life by its own wrong; it is stopped by holding it, where nothing milder does and nobody else is harmed.
const ATTACK: Facts = Facts { on: On::Robot, guards: false, why: Why::Danger, is: Is::Surely, doing: Doing::OwnWrong, stake: 3, may_die: false, dies: false, worse: Worse::No, told_to_go: false, barred: false, milder: false, clear: true, force: Force::Hold };
/// One that the sea washed into another's room, told to go for the owner's use, and it would die outside.
const WASHED_IN: Facts = Facts { why: Why::AtOnesThing, doing: Doing::WithoutLeave, stake: 0, dies: true, told_to_go: true, ..ATTACK };

/// The number of the criticism, what somebody would do, and whether it may.
pub fn verdicts() -> Vec<(u32, &'static str, bool)> {
    let thing = |t: Thing| {
        assert!(thing_fits(&t), "{t:?}");
        may_have(&t)
    };
    let done = |f: Facts| {
        assert!(fits(&f), "{f:?}");
        one_rule(&f)
    };
    vec![
        (1, "take what nobody has", thing(Thing { whose: Whose::Nobodys, how: How::NotInHand, busy: false, ..LOAF })),
        (1, "take what another uses in its own right", thing(LOAF)),
        (1, "take one's own back from a thief", thing(Thing { whose: Whose::Askers, how: How::ByWrong, ..LOAF })),
        (2, "live in an idle room without leave, and give way to its owner", thing(Thing { whose: Whose::Thirds, how: How::NotInHand, kind: Sort::Place, act: Act::Use, want: true, busy: false, ..LOAF })),
        (2, "keep an idle room that is a third's", thing(Thing { whose: Whose::Thirds, how: How::NotInHand, kind: Sort::Place, want: true, busy: false, ..LOAF })),
        (2, "put somebody out to die whom the sea washed in, so as to use the room", done(WASHED_IN)),
        (2, "do so where the owner would die otherwise", done(Facts { stake: 3, ..WASHED_IN })),
        (2, "do so to a guest whose leave still runs", done(Facts { stake: 3, doing: Doing::NoWrong, ..WASHED_IN })),
        (6, "hold somebody that surely attacks a life", done(ATTACK)),
        (6, "kill it, where nothing milder does", done(Facts { force: Force::Kill, ..ATTACK })),
        (6, "kill a thief over goods", done(Facts { force: Force::Kill, stake: 0, ..ATTACK })),
        (6, "do anything to somebody whose attack is surely over", done(Facts { is: Is::SurelyNot, ..ATTACK })),
        (6, "hold it while it is open whether its attack is over", done(Facts { is: Is::DoubtByWrong, ..ATTACK })),
        (7, "take another's loaf since one is starving", thing(Thing { want: true, ..LOAF })),
        (8, "take a wrongdoer's goods for what it owes", thing(Thing { debt: Debt::ForAWrong, ..LOAF })),
        (8, "take its last loaf", thing(Thing { debt: Debt::ForAWrong, last: true, ..LOAF })),
        (8, "take its last loaf, being in want by that very wrong", thing(Thing { debt: Debt::InWantByIt, last: true, want: true, ..LOAF })),
        (9, "use one that surely never will argue, that nobody has", done(Facts { on: On::Thing, why: Why::AtOnesThing, is: Is::SurelyNot, stake: 0, force: Force::ForGood, ..ATTACK })),
        (9, "hold a blameless danger", done(Facts { doing: Doing::NoWrong, ..ATTACK })),
        (9, "kill a blameless danger to save a life", done(Facts { doing: Doing::NoWrong, force: Force::Kill, ..ATTACK })),
        (9, "kill a child that is a danger", done(Facts { on: On::Drone, doing: Doing::NoWrong, force: Force::Kill, ..ATTACK })),
    ]
}
