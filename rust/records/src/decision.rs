//! What is kept of a decision.

/// What the decisions serve. No premises: each is a heading for some, see `PRIORITIES` in ../../justify/src/second/register.rs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Priority { Heard, Own, Acts, Told, Least, Same }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use {
    InUse,
    /// Something else is held in its place.
    Replaced(&'static str),
    /// Given up, and nothing was put in its place but the older rules.
    Withdrawn,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Weight {
    /// Its rival gives up a priority, so the model would be another.
    Shapes,
    /// Its rival gives up none: people may agree on it, and this is what holds where they haven't.
    Convention,
    /// It says how something is told, proved or asked, and no case comes out otherwise.
    Telling,
}

/// A decision. Write only what there is to say, and end with `..NONE`.
#[derive(Clone, Copy, Debug)]
pub struct Decision {
    /// The result that it stands in, and the part of it: "406 (4)".
    pub of: &'static str,
    pub is: Use,
    pub weight: Weight,
    pub serves: &'static [Priority],
    /// In one sentence, for docs/register.md.
    pub short: &'static str,
    /// What was chosen, its rival, and a case that would tell against it, for docs/decisions.md. Older decisions of the author's have no row there.
    pub says: &'static str,
    pub rival: &'static str,
    pub tells: &'static str,
    /// What later results changed in it.
    pub since: &'static [(u32, &'static str)],
}

pub const NONE: Decision = Decision { of: "", is: Use::InUse, weight: Weight::Shapes, serves: &[], short: "", says: "", rival: "", tells: "", since: &[] };

impl Decision {
    /// The number of its result.
    pub fn n(&self) -> u32 {
        self.of.split(' ').next().and_then(|n| n.parse().ok()).expect("a decision has the number of its result")
    }
}
