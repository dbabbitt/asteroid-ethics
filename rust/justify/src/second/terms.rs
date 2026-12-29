//! Words that several tables use, each with all the values it has. A table that asks for one of these says so by its type, and a `match` over one has to answer for
//! every value: a new value is a question that the compiler puts to every table (../../docs/terms.md).
//!
//! Before there were these, the tables had numbers. 1 was "couldn't tell" in the table on neglect and "would have been told had it asked" in that on who pays, and how somebody had
//! come to be without its drone was found missing four times over, once in each place (#414, #419, #422, #427).

/// What one could tell of a harm to come (#290, #411, #412). In law: actual knowledge, constructive knowledge, none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Knew { Saw, HadItAsked, CouldntTell }

impl Knew {
    pub(super) const ALL: [Knew; 3] = [Knew::Saw, Knew::HadItAsked, Knew::CouldntTell];
    pub(super) fn could_tell(self) -> bool {
        match self {
            Knew::Saw | Knew::HadItAsked => true,
            Knew::CouldntTell => false,
        }
    }
}

/// Whether one that stood by could have done anything (#361).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Could { TellAndAvert, NotTell, NotAvert }

impl Could {
    pub(super) const ALL: [Could; 3] = [Could::TellAndAvert, Could::NotTell, Could::NotAvert];
}

impl From<Knew> for Could {
    /// For one that could have averted it, if it could tell.
    fn from(knew: Knew) -> Could {
        if knew.could_tell() { Could::TellAndAvert } else { Could::NotTell }
    }
}

/// What the one that was harmed had to do with it (#133, #182, #370). In law: nothing, volenti, a failure to mitigate, contributory fault, and a threat it might have given in to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Victim { NoPart, KnewAndCame, LetItGrow, LeftUnguarded, CouldGiveIn }

impl Victim {
    pub(super) const ALL: [Victim; 5] = [Victim::NoPart, Victim::KnewAndCame, Victim::LetItGrow, Victim::LeftUnguarded, Victim::CouldGiveIn];
}

/// In whose care the source of a harm is (#289).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum HeldBy { Nobody, Kept, Neglected }

/// Everything is one of three (#188).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Being { Robot, Drone, Good }

/// How whoever had a drone or a thing has come to be without it, or hasn't (#414, #419–#422, #427, #430).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Gone { HasIt, Died, LeftIt, HandedOver, LentIt, Robbed, TakenOnADoubt }

impl Gone {
    pub(super) const ALL: [Gone; 7] = [Gone::HasIt, Gone::Died, Gone::LeftIt, Gone::HandedOver, Gone::LentIt, Gone::Robbed, Gone::TakenOnADoubt];
}
