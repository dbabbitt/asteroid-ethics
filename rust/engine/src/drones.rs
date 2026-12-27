//! Drones and the owners that robots act for (docs/kernel.md §9.10–§9.11): a robot that can't argue or act yet needs an operator, may
//! be commissioned, destroyed, delivered or sold; and whoever acts for an owner leaves its estate to it.
//!
//! All eight settings are here (`Drones`), and all that follows from them. The rest of the engine asks this module at six places: the
//! first state and the start of a round (`begin`, `options`), a strike at a drone (`destroyed`), an estate (`kin`, `pass_prices`), the
//! conclusion (`fate`, `prices`) and the check on prices (`stray_price`). With the settings left alone, all six do nothing.

use crate::ctx::{bit, members_of, Ctx};
use crate::engine::{count_victim, remove_unit};
use crate::params::{Unit, Units};
use crate::state::{flag, State};

/// How the law protects a drone's body before it argues (../../docs/justification.md §4, `ae justify drones`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Custody {
    /// only by the dialogues it can begin: none, so killing it is no aggression
    Begun,
    /// by the dialogues it will begin, as an autonomous robot's: operation (restraint) is forbidden too
    Future,
    /// custody: custody permitted, a kill is an aggression
    Custodial,
}

/// Who may operate a drone (Drones.fiduciary).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Custodians {
    /// only robots of the drone's owner
    Owner,
    /// the owner's robots, or, when none is able, any working functional unit (necessity)
    Anyone,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Drones {
    /// ages: the last functional unit is a drone until this round (0: no drone). It can't act or
    /// defend, needs an operator from another functional unit in every round before, and may be destroyed.
    pub rounds: u8,
    /// how many drones (1 or 2): drone j is functional unit nf-1-j; with fiduciary robots, drone 0 belongs
    /// to the first owner and drone 1 to the second
    pub count: u8,
    /// how the law protects the drone before it argues
    pub custody: Custody,
    /// reproduction: the drone is commissioned during the scenario, in a round of its choosing, by a working
    /// functional unit, and upgraded `rounds` rounds later
    pub commission: bool,
    /// fiduciary robots: each robot acts for a human owner. F1 and the drone (the last F) belong to one owner,
    /// every other F to another, each agent to its own. A removed robot's estate returns to its owner (a
    /// working robot of the same owner) before any will; the owner's robots are its drone's custodians.
    pub fiduciary: bool,
    pub custodians: Custodians,
    /// drones that change owner (with fiduciary): at the start of a round one of a drone's custodians may
    /// deliver it to the other owner, once, if a working robot of that owner receives it
    pub transfer: bool,
    /// a price (with transfer): the robot that receives a drone owes the other owner a good, paid at the start
    /// of the next round it works; if it is removed first, the debt passes with its estate
    pub price: bool,
}

impl Drones {
    /// No drone, and nobody acts for an owner.
    pub const NONE: Drones =
        Drones { rounds: 0, count: 1, custody: Custody::Custodial, commission: false, fiduciary: false, custodians: Custodians::Owner, transfer: false, price: false };

    /// The option names on the command line.
    pub const OPTIONS: [&str; 8] = ["--drone", "--drones", "--custody", "--commission", "--fiduciary", "--custodians", "--transfer", "--price"];

    pub fn set(&mut self, option: &str, v: &str) {
        let on = || match v {
            "on" => true,
            "off" => false,
            _ => panic!("expected on or off, not {v}"),
        };
        match option {
            "--drone" => self.rounds = v.parse().unwrap(),
            "--drones" => self.count = v.parse().unwrap(),
            "--commission" => self.commission = on(),
            "--fiduciary" => self.fiduciary = on(),
            "--transfer" => self.transfer = on(),
            "--price" => self.price = on(),
            "--custodians" => {
                self.custodians = match v {
                    "owner" => Custodians::Owner,
                    "anyone" => Custodians::Anyone,
                    x => panic!("custodians: owner anyone, not {x}"),
                }
            }
            "--custody" => {
                self.custody = match v {
                    "begun" => Custody::Begun,
                    "future" => Custody::Future,
                    "custodial" => Custody::Custodial,
                    x => panic!("custody: begun future custodial, not {x}"),
                }
            }
            x => panic!("{x} is no option of drones"),
        }
    }
}

/// The drones, as (j, unit): drone j is functional unit nf-1-j.
pub fn units(ctx: &Ctx) -> impl Iterator<Item = (usize, Unit)> + '_ {
    let d = ctx.p.drones;
    (0..if d.rounds > 0 { d.count } else { 0 }).map(move |j| ctx.nf - 1 - j as Unit).enumerate()
}

/// x's owner's units now: F1 and the last F share one owner, the other Fs another, and each agent has its own; a drone delivered to the
/// other owner (State::moved) is on that owner's side.
fn fleet(ctx: &Ctx, x: Unit, moved: Units) -> Units {
    let first = bit(0) | bit(ctx.nf - 1);
    let owned = ctx.fs | first;
    if owned & bit(x) == 0 {
        return bit(x);
    }
    let side = |y: Unit| (first & bit(y) != 0) != (moved & bit(y) != 0);
    members_of(owned).filter(|&y| side(y) == side(x)).fold(0, |m, y| m | bit(y))
}

/// Those that take the estate left by `from` before any will: the robots of its owner, if robots act for owners.
pub fn kin(ctx: &Ctx, from: Unit, moved: Units) -> Units {
    if ctx.p.drones.fiduciary { fleet(ctx, from, moved) } else { 0 }
}

/// The first state: each drone is there already, or still to be commissioned.
pub fn begin(ctx: &Ctx, st: &mut State) {
    for (_, u) in units(ctx) {
        let d = bit(u);
        if ctx.p.drones.commission {
            st.alive &= !d;
            st.unbuilt |= d;
        } else {
            st.drone |= d;
            st.outside |= d;
        }
    }
}

/// Who may commission or operate drone unit u: working functional units that aren't drones, and with
/// fiduciary robots those of its owner (Drones.custodians: anyone, when none of the owner's can).
fn custodians(ctx: &Ctx, s: &State, u: Unit) -> Units {
    let able = s.workers() & ctx.fs & !s.drone & !bit(u);
    let fleet = owners_robots(ctx, s, u);
    if ctx.p.drones.fiduciary && (ctx.p.drones.custodians == Custodians::Owner || able & fleet != 0) {
        able & fleet
    } else {
        able
    }
}

/// The robots of drone u's present owner: its first owner's, or, once delivered (Drones.transfer), the other's.
fn owners_robots(ctx: &Ctx, s: &State, u: Unit) -> Units {
    fleet(ctx, u, s.moved) & ctx.fs
}

/// Reproduction, at the start of a round: each drone not yet built may be commissioned by one of its
/// custodians, or not (each is a scenario). Then the drones age (`round`).
pub fn options(ctx: &Ctx, st: &State) -> Vec<State> {
    let mut first = *st;
    for j in 0..2 {
        // a debtor that works pays a creditor that works
        let (d, c) = (first.debtor[j], first.creditor[j]);
        if d != 0 && c != 0 && st.workers() & bit(d - 1) != 0 && st.workers() & bit(c - 1) != 0 {
            (first.debtor[j], first.creditor[j]) = (0, 0);
        }
    }
    let mut v = vec![first];
    for (j, u) in units(ctx) {
        let d = bit(u);
        if st.unbuilt & d == 0 {
            continue;
        }
        let mut more = vec![];
        for s in &v {
            if custodians(ctx, s, u) != 0 {
                let mut age = s.age;
                age[j] = 0;
                more.push(State { alive: s.alive | d, drone: s.drone | d, outside: s.outside | d, unbuilt: s.unbuilt & !d, age, flags: s.flags | flag::COMMISSIONED, ..*s });
            }
        }
        v.extend(more);
    }
    if ctx.p.drones.transfer && ctx.p.drones.fiduciary {
        // a custodian may deliver a drone to the other owner, whose working robot receives it
        for (j, u) in units(ctx) {
            let d = bit(u);
            let mut more = vec![];
            for s in &v {
                let receivers = s.workers() & !s.drone & ctx.fs & !owners_robots(ctx, s, u);
                if s.drone & d != 0 && s.moved & d == 0 && custodians(ctx, s, u) & owners_robots(ctx, s, u) != 0 && receivers != 0 {
                    // the receiver: the first working robot of the other owner
                    let r = receivers.trailing_zeros() as Unit;
                    // the seller: the first custodian of the present owner
                    let seller = (custodians(ctx, s, u) & owners_robots(ctx, s, u)).trailing_zeros() as Unit;
                    let (mut debtor, mut creditor) = (s.debtor, s.creditor);
                    if ctx.p.drones.price {
                        (debtor[j], creditor[j]) = (r + 1, seller + 1);
                    }
                    more.push(State { moved: s.moved | d, flags: s.flags | flag::TRANSFERRED, debtor, creditor, ..*s });
                }
            }
            v.extend(more);
        }
    }
    v.into_iter().map(|s| round(ctx, &s)).collect()
}

/// The drones' round: once a drone has been one for Drones.rounds rounds it is upgraded and enters; until
/// then it needs an operator. Operation is restraint, so it is given only where the law permits it (not
/// under Custody::Future), by one of its custodians.
fn round(ctx: &Ctx, st: &State) -> State {
    let mut s = *st;
    for (j, u) in units(ctx) {
        let d = bit(u);
        if s.drone & d == 0 {
            continue;
        }
        if s.alive & d == 0 {
            s.drone &= !d;
            continue;
        }
        if s.age[j] >= ctx.p.drones.rounds {
            s.drone &= !d;
            s.outside &= !d;
            continue;
        }
        s.age[j] += 1;
        if ctx.p.drones.custody == Custody::Future || custodians(ctx, &s, u) == 0 {
            remove_unit(ctx, &mut s, u);
            s.lost += 1;
            s.flags |= flag::UNATTENDED;
            s.drone &= !d;
        }
    }
    s
}

/// x's part in the prices when its estate passes to h: what it owes and what it is owed go along.
pub fn pass_prices(s: &mut State, x: Unit, h: Option<Unit>) {
    for j in 0..2 {
        let (d, c) = (s.debtor[j], s.creditor[j]);
        if d == x + 1 {
            // the debt passes with the estate; the creditor inheriting it ends it; with no heir it is lost
            match h {
                Some(h) if h + 1 == c => (s.debtor[j], s.creditor[j]) = (0, 0),
                Some(h) => s.debtor[j] = h + 1,
                None => {
                    (s.debtor[j], s.creditor[j]) = (0, 0);
                    s.flags |= flag::UNPAID;
                }
            }
        } else if c == x + 1 {
            // the claim passes with the estate; with no heir it is the absent owner's, and lapses in the model
            match h {
                Some(h) if h + 1 == d => (s.debtor[j], s.creditor[j]) = (0, 0),
                Some(h) => s.creditor[j] = h + 1,
                None => {
                    (s.debtor[j], s.creditor[j]) = (0, 0);
                    s.flags |= flag::UNCOLLECTED;
                }
            }
        }
    }
}

/// A strike at f, if f is a drone. Returns whether that is all there is to it: where only dialogues it can begin protect it (Custody::Begun)
/// it is destroyed and that is no aggression. Else the strike goes on like any other.
pub fn destroyed(ctx: &Ctx, s: &mut State, f: Unit) -> bool {
    if s.drone & bit(f) == 0 {
        return false;
    }
    s.flags |= flag::DRONE_DESTROYED;
    s.drone &= !bit(f);
    if ctx.p.drones.custody != Custody::Begun {
        return false;
    }
    remove_unit(ctx, s, f);
    count_victim(ctx, s, f);
    true
}

/// What became of the drones (`Outcome::drone`): 0 nothing to tell, 1 lost for want of an operator, 2 destroyed, 3 never commissioned.
pub fn fate(ctx: &Ctx, flags: u32) -> u8 {
    if flags & flag::UNATTENDED != 0 {
        1
    } else if flags & flag::DRONE_DESTROYED != 0 {
        2
    } else if ctx.p.drones.commission && flags & flag::COMMISSIONED == 0 {
        3
    } else {
        0
    }
}

/// What became of the prices (`Outcome::price`): bit 0 unpaid, bit 1 uncollected.
pub fn prices(flags: u32) -> u8 {
    (flags & flag::UNPAID != 0) as u8 | ((flags & flag::UNCOLLECTED != 0) as u8) << 1
}

/// A removed unit that still holds or owes a price, which nobody should.
pub fn stray_price(s: &State) -> Option<Unit> {
    (0..2).flat_map(|j| [s.debtor[j], s.creditor[j]]).find(|&u| u != 0 && s.alive & bit(u - 1) == 0).map(|u| u - 1)
}
