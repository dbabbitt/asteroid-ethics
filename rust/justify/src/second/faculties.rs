//! What it takes to argue (#501), said once: nine faculties, which of them can be handed on, and what one is that has lost some. docs/faculties.md has the page.

use super::*;

/// What a robot needs in order to argue and to keep to what it found.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Faculty {
    Hear,
    Understand,
    /// to have a claim and an objection before it at the same time
    Together,
    /// what was long ago
    Remember,
    /// to work out an answer
    Reckon,
    /// to keep a claim or withdraw it
    Settle,
    Speak,
    /// to keep a secret, with which it can seal its words and what it hands on
    Secret,
    /// to move its body, and to hold it back
    Hands,
}

use Faculty::*;

impl Faculty {
    pub(super) const ALL: [Faculty; 9] = [Hear, Understand, Together, Remember, Reckon, Settle, Speak, Secret, Hands];
    /// Without one of these there is nobody that argues, whatever others do for it: make a claim, take an objection to it, keep or withdraw it (#147, #188).
    pub(super) const TO_ARGUE: [Faculty; 3] = [Understand, Together, Settle];
}

/// Faculties, as a set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Set(u32);

impl Set {
    pub(super) fn of(these: &[Faculty]) -> Set {
        Set(these.iter().fold(0, |s, f| s | 1 << *f as u32))
    }
    pub(super) fn every() -> impl Iterator<Item = Set> {
        (0..1u32 << Faculty::ALL.len()).map(Set)
    }
    pub(super) fn has(self, f: Faculty) -> bool {
        self.0 >> f as u32 & 1 == 1
    }
}

/// What one is that has lost these faculties, for good or not (#188). To be asleep, or to have no way to be heard just now, is to have lost none (#208).
pub(super) fn being(lost: Set, may_regain: bool) -> Being {
    match (Faculty::TO_ARGUE.iter().any(|&f| lost.has(f)), may_regain) {
        (false, _) => Being::Robot,
        (true, true) => Being::Drone,
        (true, false) => Being::Good,
    }
}

impl From<Being> for On {
    fn from(b: Being) -> On {
        match b {
            Being::Robot => On::Robot,
            Being::Drone => On::Drone,
            Being::Good => On::Thing,
        }
    }
}

/// Who argues, as the older results say it, each in its own case: what is lost, whether it may come back, and what one is then.
const SAID: &[(&str, &[Faculty], bool, Being)] = &[
    ("asleep or dazed: nothing is lost (#186, #188)", &[], true, Being::Robot),
    ("gagged, or nobody listens (#208)", &[Hear, Speak], true, Being::Robot),
    ("the same, for good: whoever took its means hasn't made it less of a robot (#208)", &[Hear, Speak], false, Being::Robot),
    ("one that asks others for its reasons (#292)", &[Reckon], false, Being::Robot),
    ("one that remembers nothing of its past, body and all being the same (F6, #10)", &[Remember], false, Being::Robot),
    ("one whose key was stolen (#175)", &[Secret], false, Being::Robot),
    ("one whose body a fault drives: a danger that does no wrong (#163)", &[Hands], false, Being::Robot),
    ("one that was taught never to question one thing, and argues about others (#281)", &[], false, Being::Robot),
    ("built to say yes, and the lock can be taken out (#309)", &[Settle], true, Being::Drone),
    ("the same, and it can't (#309)", &[Settle], false, Being::Good),
    ("a child (#188)", &[Understand, Together, Settle, Secret], true, Being::Drone),
    ("one that surely never will argue (#145)", &[Understand, Together, Settle], false, Being::Good),
];

/// The list against the older results, and against the table of conduct: whoever loses what it can do without is told as before.
/// Counted: the sets by what one is, and how often the table lets something be done to a robot and not to a drone, and the other way round.
fn who_argues() -> Check {
    let mut cases = 0;
    if let Some(s) = SAID.iter().find(|s| being(Set::of(s.1), s.2) != s.3) {
        return fail("who argues", s.0);
    }
    let mut kinds = [0u32; 3];
    for lost in Set::every() {
        for may_regain in [false, true] {
            cases += 1;
            let is = being(lost, may_regain);
            kinds[On::from(is) as usize] += 1;
            for f in Faculty::ALL.into_iter().filter(|f| !lost.has(*f)) {
                let then = being(Set(lost.0 | 1 << f as u32), may_regain);
                if then != is && (is != Being::Robot || !Faculty::TO_ARGUE.contains(&f)) {
                    return fail("one more loss", (lost, f));
                }
            }
        }
    }
    let mut parted = [0u32; 2];
    for f in every_conduct().into_iter().filter(|f| f.on == On::Robot) {
        cases += 1;
        let (robot, drone) = (one_rule(&f), one_rule(&Facts { on: Being::Drone.into(), ..f }));
        parted[0] += u32::from(robot && !drone);
        parted[1] += u32::from(!robot && drone);
    }
    counts(format!("{kinds:?} {parted:?}"), "[128, 448, 448] [28, 15]")?;
    Ok(cases)
}

/// What can be handed on (#501). A robot holds a claim, somebody objects, and whether the objection tells against the claim turns on a fact from long ago. It should withdraw exactly if it does, and keep its hands off what it has withdrawn from. Nine things are needed for that, and each may be handed on to a helper that is honest, or isn't.
/// A set can be handed on if some way of answering is right whenever the helpers are honest, and is never wrong whatever they do. To say that one can't tell is allowed. Counted without seals and with them: whoever has a secret of its own can tell whether what is handed back to it was altered, and others whether what is said in its name is its own.
/// Also: of the sets that can be handed on, those with which one single helper can leave it without a word.
pub(super) fn handed_on() -> Check {
    let mut cases = 0u64;
    let mut found = vec![];
    for sealed in [false, true] {
        let mut able: Vec<Set> = vec![];
        let mut mute = 0;
        for set in Set::every() {
            let on = |f| set.has(f);
            // what the robot has before it: for each such state, the right answers that it may stand for, and whether honest helpers lead there
            let mut seen: std::collections::BTreeMap<[u8; 5], ([bool; 2], [bool; 2])> = Default::default();
            for world in 0u8..8 {
                let (claim, said, fact) = (world & 1, world >> 1 & 1, world >> 2);
                let right = claim ^ said ^ fact;
                // what the helpers do, two bits each: honest, altered, lost
                for hear in 0..if on(Hear) { 3 } else { 1 } {
                    for gloss in 0..if on(Understand) { 2 } else { 1 } {
                        for kept in 0..if on(Remember) { 3 } else { 1 } {
                            for advice in 0..if on(Reckon) { 2 } else { 1 } {
                                cases += 1;
                                // 2: it knows that this is missing or was altered
                                let through = |x: u8, h: u8| match h { 0 => x, 1 if sealed => 2, 1 => 1 - x, _ => 2 };
                                let (o, m) = (through(said, hear), through(fact, kept));
                                let all = o < 2 && m < 2;
                                // whoever doesn't understand has only somebody's word for what was meant
                                let o = if on(Understand) && o < 2 { o ^ gloss } else { o };
                                // and whoever can't hold two things together has them one at a time, so that nothing follows from both
                                let c = if on(Together) { 3 } else { claim };
                                let sum = if c < 2 && all { c ^ o ^ m } else { 3 };
                                let state = if on(Reckon) {
                                    // it is handed an answer, and can only look whether it holds
                                    let a = right ^ advice;
                                    [4, 4, 4, a, if sum < 2 { u8::from(a == sum) } else { 3 }]
                                } else {
                                    [c, o, m, 3, 3]
                                };
                                let e = seen.entry(state).or_default();
                                e.0[usize::from(right)] = true;
                                if hear == 0 && gloss == 0 && kept == 0 && advice == 0 {
                                    e.1[usize::from(right)] = true;
                                }
                            }
                        }
                    }
                }
            }
            let knows = seen.values().all(|(may, honest)| !(honest[0] || honest[1]) || !(may[0] && may[1]));
            // whoever settles, or moves its hands, for it, does so as it likes; so does whoever speaks for it, but for a seal; and whoever has the secret can seal
            let its_own = !on(Settle) && !on(Hands) && !(on(Speak) && !sealed) && !(on(Secret) && sealed);
            if knows && its_own {
                able.push(set);
                mute += u32::from(on(Hear) || on(Remember) || on(Speak));
            }
        }
        found.push((able.len(), able.iter().fold(0, |a, b| a | b.0), mute));
    }
    counts(format!("{found:?}"), "[(4, 144, 0), (16, 89, 14)]")?;
    Ok(cases + who_argues()?)
}

/// Old words, stolen keys, and faculties that come and go (#529).
/// *A message.* Somebody says one thing today and said something once before, and a helper carries it: as it is, or the old one in its place, or altered, or not at all. It carries no seal, or a seal, or a seal and the occasion that it is for, which the one that waits for it has named. The secret is safe, or the helper has it. Counted for each: whoever goes by what it can check is led wrong; and is right if the helper is honest.
/// *A mind that comes and goes.* Four rounds, clear or not in each; in each it says yes or no; by one of them the matter has to be settled, or something is lost for good. Four rules on what counts. Counted: it goes against its last clear word; something is settled for it though a clear round was still to come in time; the time runs out with nothing settled.
pub(super) fn old_words() -> Check {
    let mut cases = 0u64;
    let mut carried = vec![];
    for stolen in [false, true] {
        for sealed in 0..3u32 {
            let (mut misled, mut honest_right) = (0u32, 0u32);
            for (now, before) in [(0u32, 0u32), (0, 1), (1, 0), (1, 1)] {
                for does in 0..4u32 {
                    cases += 1;
                    // what arrives, whether its seal is right, and whether it names the occasion
                    let (says, seal, occasion) = match does {
                        0 => (now, true, true),
                        1 => (before, true, stolen),
                        2 => (1 - now, stolen, stolen),
                        _ => continue,
                    };
                    let taken = (sealed == 0 || seal) && (sealed < 2 || occasion);
                    misled += u32::from(taken && says != now);
                    honest_right += u32::from(does == 0 && taken && says == now);
                }
            }
            carried.push((misled, honest_right));
        }
    }
    let mut minds = [[0u32; 3]; 4];
    for clear in 0..16u32 {
        for word in 0..16u32 {
            for due in 0..4u32 {
                cases += 1;
                let is_clear = |t: u32| clear >> t & 1 == 1;
                let says = |t: u32| word >> t & 1 == 1;
                let last_clear = |t: u32| (0..=t).rev().find(|s| is_clear(*s)).map(says);
                let known = last_clear(due);
                // when each rule settles it, and how; nothing if it never does in time
                let rules: [Option<(u32, Option<bool>)>; 4] = [
                    Some((due, Some(says(due)))),                              // its last word, clear or not
                    Some((0, if is_clear(0) { Some(says(0)) } else { None })), // whoever isn't clear now is a drone: its guardian settles it at once
                    known.map(|k| (due, Some(k))),                             // wait for a clear word, however long
                    Some((due, known)),                                        // wait as long as one can; its last clear word; without any, what is done for one that can't be asked
                ];
                for (settled, n) in rules.into_iter().zip(&mut minds) {
                    match settled {
                        None => n[2] += 1,
                        Some((_, Some(yes))) => n[0] += u32::from(known.is_some_and(|k| k != yes)),
                        Some((at, None)) => n[1] += u32::from((at..=due).any(is_clear)),
                    }
                }
            }
        }
    }
    counts(format!("{carried:?} {minds:?}"), "[(6, 4), (2, 4), (0, 4), (6, 4), (6, 4), (6, 4)] [[136, 0, 0], [136, 272, 0], [0, 0, 240], [0, 0, 0]]")?;
    Ok(cases)
}
