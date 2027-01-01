//! What is kept of a result.

use crate::premise::Id;

/// Who stands behind a choice in it. What is proved needs nobody.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// Nothing is chosen in it, or `says` tells by whom.
    Plain,
    /// Chosen by Claude, and the author hasn't reviewed it yet.
    ToReview,
    /// Chosen by Claude, and reviewed by the author with many others.
    Reviewed,
    /// The author decided something in it on that day.
    ByAuthor(&'static str),
    /// The author spoke of it by itself on that day.
    Confirmed(&'static str),
}

/// A result. Write only what there is to say, and end with `..NONE`.
#[derive(Clone, Copy, Debug)]
pub struct Result {
    pub n: u32,
    pub title: &'static str,
    /// In a few words (at most 130 with the rest of the cell); the reasons are in the full text.
    pub says: &'static str,
    pub standing: Standing,
    /// The premises it uses.
    pub rests: &'static [Id],
    /// The results it takes as given.
    pub on: &'static [u32],
    /// The same two as the page prints them, where they are no plain list ("R7 or R7′"). It has to name the same ones.
    pub rests_in: &'static str,
    /// The theorems in lean/Justify.lean that show it.
    pub lean: &'static [&'static str],
    /// What else shows it, and within which bounds.
    pub shown: &'static str,
    /// The results it speaks of.
    pub see: &'static [u32],
    /// Criticisms and other people it answers.
    pub also: &'static str,
    /// Both as the page prints them, where they are mixed. It has to name the same results.
    pub see_in: &'static str,
    /// The older results that don't stand as they were. That they were amended is printed beside them from here.
    pub amends: &'static [u32],
    /// Results that cite one of those, were read again, and stand: nothing in them rests on what was changed.
    pub stand: &'static [u32],
    /// Results that cite one of those and have a sentence that holds no longer as it is written, with how it is to be read. They are about something else, and that stands. docs/reread.md lists them.
    pub gloss: &'static [(u32, &'static str)],
    /// The page in docs/results/ that has its full text, if it has one.
    pub full: &'static str,
}

pub const NONE: Result = Result { n: 0, title: "", says: "", standing: Standing::Plain, rests: &[], on: &[], rests_in: "", lean: &[], shown: "", see: &[], also: "", see_in: "", amends: &[], stand: &[], gloss: &[], full: "" };

impl Result {
    /// Later results that changed it.
    pub fn amended_by(&self) -> impl Iterator<Item = u32> + '_ {
        crate::results().filter(|r| r.amends.contains(&self.n)).map(|r| r.n)
    }

    /// Whether it takes that one as given, or speaks of it: in its lists, in its row, or in its full text.
    pub fn names(&self, n: u32) -> bool {
        self.on.contains(&n) || self.see.contains(&n) || crate::check::numbers(self.says).contains(&n) || crate::texts::named_by(self.n).contains(&n)
    }

    /// Whether something in it waits for the author.
    pub fn waits(&self) -> bool {
        self.standing == Standing::ToReview || self.says.contains("to be reviewed")
    }
}
