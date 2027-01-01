//! What a premise is. To name one in a record is to name a value here, so a result can't rest on one that doesn't exist.

macro_rules! ids {
    ($($id:ident $printed:literal),+ $(,)?) => {
        /// A premise, by its number in docs/premises.md. A prime is an underscore and a number there: `R7_2` is R7″.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub enum Id { $($id),+ }

        impl Id {
            pub const EACH: &'static [Id] = &[$(Id::$id),+];

            /// As the pages print it.
            pub fn printed(self) -> &'static str {
                match self { $(Id::$id => $printed),+ }
            }
        }
    };
}

ids! {
    R1 "R1", R2 "R2", R3 "R3", R4 "R4", R5 "R5", R6 "R6", R7 "R7", R7_1 "R7′",
    R7_2 "R7″", R7_3 "R7‴", R8 "R8", R9 "R9", R10 "R10", R11 "R11", R12 "R12", R13 "R13",
    R14 "R14", R15 "R15", R16 "R16", R17 "R17", R18 "R18", R18_1 "R18′", R19 "R19", R20 "R20",
    R21 "R21", R22 "R22", R23 "R23", R24 "R24", R25 "R25", R26 "R26", R27 "R27", R28 "R28",
    R29 "R29", R30 "R30", R31 "R31", R32 "R32", R33 "R33", R34 "R34", R35 "R35", R36 "R36",
    R37 "R37", R38 "R38", R39 "R39", C1 "C1", C2 "C2", C3 "C3", C4 "C4", C5 "C5",
    C6 "C6", C7 "C7", C8 "C8", C9 "C9", C10 "C10", C11 "C11", C12 "C12", C13 "C13",
    C14 "C14", C15 "C15", F1 "F1", F2 "F2", F3 "F3", F4 "F4", F5 "F5", F6 "F6",
    F7 "F7", F8 "F8", F9 "F9", F10 "F10", F11 "F11", D1 "D1", D2 "D2", D3 "D3",
    D4 "D4", D5 "D5",
}

/// Under which heading it stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// what arguing presupposes
    Readings,
    /// both options pass the test, and the parties choose
    Conventions,
    Facts,
    /// choices of the model
    Design,
}

pub struct Premise {
    pub id: Id,
    pub of: Kind,
    pub says: &'static str,
    /// Assumed, derived, or what else there is to know; nothing for a fact.
    pub status: &'static str,
}
