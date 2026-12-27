//! Burdens (docs/kernel.md §9.12, ../../docs/justification.md §3): a D may pass a hazard to a functional unit, which then can't propose
//! for a round.
//!
//! Both settings are here (`Burdens`), and all that follows from them. The rest of the engine asks this module at four places: the strikes
//! open to a D (`strikes`), an imposition (`impose`), enforcement against whoever imposed one (`give_back`), and the start of the strikes,
//! when last round's burdens are dropped or slide on (`pass_on`). Turned off, no unit ever holds one.

use crate::ctx::{bit, Ctx};
use crate::engine::note_wrong;
use crate::params::{Unit, Units};
use crate::state::{flag, wrong, State, Strike, NOBODY};

/// Whose act a burden's harm is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Reading {
    /// nobody imposes any
    Off,
    /// an imposed burden is its imposer's aggression (R14), and is handed back to it: it can't propose for a round, and its
    /// victim can
    Instrument,
    /// it uses nothing of the receiver's: nobody answers for it
    Contact,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Burdens {
    pub reading: Reading,
    /// an imposed burden is not contained: each round it passes to the next functional unit (no one's act)
    pub spread: bool,
}

impl Burdens {
    pub const NONE: Burdens = Burdens { reading: Reading::Off, spread: false };

    /// The option names on the command line.
    pub const OPTIONS: [&str; 2] = ["--burdens", "--spread"];

    pub fn set(&mut self, option: &str, v: &str) {
        match (option, v) {
            ("--burdens", "off") => self.reading = Reading::Off,
            ("--burdens", "instrument") => self.reading = Reading::Instrument,
            ("--burdens", "contact") => self.reading = Reading::Contact,
            ("--burdens", x) => panic!("burdens: off instrument contact, not {x}"),
            ("--spread", "on") => self.spread = true,
            ("--spread", "off") => self.spread = false,
            ("--spread", x) => panic!("expected on or off, not {x}"),
            (x, _) => panic!("{x} is no option of burdens"),
        }
    }
}

/// The impositions open to a D.
pub fn strikes<'a>(ctx: &Ctx, targets: &'a [Unit]) -> impl Iterator<Item = Strike> + 'a {
    let any = ctx.p.burdens.reading != Reading::Off;
    targets.iter().filter(move |_| any).map(|f| Strike::Impose(*f))
}

/// D number i imposes a burden on f, for all to see (W3).
pub fn impose(ctx: &Ctx, s: &mut State, i: usize, f: Unit) {
    s.burdened |= bit(f);
    s.flags |= flag::IMPOSED;
    // grading by consequence (C11) comes to the same as the instrument reading: the act is the silencing it causes
    if ctx.p.burdens.reading == Reading::Instrument {
        note_wrong(ctx, s, i, wrong::IMPOSE, NOBODY);
        s.revealed |= bit(ctx.d_unit(i));
    }
}

/// D number i gets its burden back, while its victim still holds it: that frees the victim, and takes no force on a body (premises.md #40,
/// #119). A burden that is gone already leaves nothing to return.
pub fn give_back(ctx: &Ctx, s: &mut State, i: usize) {
    if s.burdened & !ctx.ds != 0 || s.flags & flag::RETURNED != 0 && s.burdened & ctx.ds != 0 {
        s.burdened = s.burdened & ctx.ds | bit(ctx.d_unit(i));
        s.flags |= flag::RETURNED;
    }
    s.wrong[i] = wrong::NONE;
    s.bad &= !(1 << i);
    s.known[i] = 0;
}

/// Last round's burdens were held through this round's proposals. Contained, they are dropped now; uncontained (`--spread on`) each passes
/// to the next functional unit alive, by no one's act.
pub fn pass_on(ctx: &Ctx, s: &mut State) {
    let held: Units = s.burdened & s.alive;
    s.burdened = 0;
    if ctx.p.burdens.spread {
        let fs: Vec<Unit> = ctx.fs_list().filter(|f| s.alive & bit(*f) != 0).collect();
        for (i, f) in fs.iter().enumerate() {
            if held & bit(*f) != 0 && fs.len() > 1 {
                s.burdened |= bit(fs[(i + 1) % fs.len()]);
            }
        }
    }
}
