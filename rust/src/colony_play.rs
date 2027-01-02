//! `ae colony`: running, logging, replaying and watching the world of colony.rs.
//!
//!   ae colony [--seed N] [--turns N, 150] [--crew N, 9] [--bad N, 2] [--wear PERCENT, 6]
//!             in a terminal: watch it, forward and back; else print the log
//!     --log FILE               write the log
//!     --replay FILE [--until T]   play a log again; from turn T, or where it ends, the characters go on by themselves
//!     --plain                  print the log
//!     --survey N               N worlds from --seed on: every case for review or with a hard verdict, with where to see it
//!
//! A log is the acts, one a line, under the turn they belong to. Lines that start with `|` say what came of them
//! and are worked out again on replay, so a log can be edited: change, add or remove acts and replay it. Its last
//! line has a digest of the end, so a replay says whether it came out the same.
//!
//! What to look for in a log: `review` (no ledger row was found for the case, or a sound robot did wrong), `hard`
//! (the ledger's verdict, and somebody loses by it), `BROKEN` (the simulator contradicts itself).

use crate::colony::{amount, Act, Ground, Id, Line, Step, Tag, Unit, What, World, H, NAMES, W};
use crate::colony_law::{crossing, Kind, Passage, ROLES};
use crate::colony_mind::{decide, weather, world, Setup};
use crate::sim::{fit, strip, Keys};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::hash::{Hash, Hasher};

const RED: &str = "\x1b[31m";
const DIM: &str = "\x1b[2m";
const BOLD: &str = "\x1b[1m";
const REV: &str = "\x1b[7m";
const OFF: &str = "\x1b[0m";
/// A colour for each unit, and for its places.
const HUES: [&str; 6] = ["\x1b[36m", "\x1b[33m", "\x1b[32m", "\x1b[35m", "\x1b[34m", "\x1b[96m"];
/// How long a wrong may stay open before the end of a run asks why, in turns.
const STALE: u32 = 30;

#[derive(Clone, Debug)]
enum Entry {
    Did(Step),
    Came(Line),
}

/// A run: the world before each turn and after the last, and what happened in each.
struct Run {
    set: Setup,
    worlds: Vec<World>,
    turns: Vec<Vec<Entry>>,
}

/// The acts of a log, turn by turn.
type Script = Vec<Vec<Step>>;

/// Case -> how many, the first turn that shows it, and its text.
type Cases = BTreeMap<String, (usize, usize, String)>;

/// Apply one step and record it with what came of it. An act of a character that can't be done is no act; one
/// from a log or typed is reported.
fn apply(w: &mut World, step: Step, given: bool, out: &mut Vec<Entry>) {
    let before = w.wrongs.len();
    let done = w.act(&step);
    if done.is_err() && !given {
        w.out.clear();
        return;
    }
    out.push(Entry::Did(step));
    if let Err(why) = done {
        w.out.clear();
        out.push(Entry::Came(Line { tag: Tag::Impossible, key: "impossible".into(), text: why, cite: "" }));
        return;
    }
    out.extend(w.out.drain(..).map(Entry::Came));
    sound(w, before, out);
}

/// Wrongs since number `from` that a robot of sound character did, other than by mistake.
fn sound(w: &World, from: usize, out: &mut Vec<Entry>) {
    for k in from..w.wrongs.len() {
        let x = &w.wrongs[k];
        let sound = x.by == Some(x.hand) && !w.units[x.hand].now().ill();
        if sound && !x.mistake {
            let text = format!("{}, of sound character, did wrong {k}: its character or the rule is off", NAMES[x.hand]);
            out.push(Entry::Came(Line { tag: Tag::Review, key: format!("a sound robot's {}", x.what.name()), text, cite: "" }));
        }
    }
}

/// JSON-ready view of a colony run for the visualizer stream.
pub struct ColonyRunView {
    pub seed: u64,
    pub world: serde_json::Value,
    pub robots: Vec<serde_json::Value>,
    pub deposits: Vec<serde_json::Value>,
    pub events: Vec<serde_json::Value>,
}

fn colony_act_label(act: &Act) -> Option<&'static str> {
    Some(match act {
        Act::Goes(_) => "Goes",
        Act::Uses(_) => "Uses",
        Act::Marks(_) => "Marks",
        Act::Leaves(_) => "Leaves",
        Act::Gathers(_) => "Gathers",
        Act::Eats => "Eats",
        Act::Gives(_, _, _) => "Gives",
        Act::Sells(_, _, _) => "Sells",
        Act::Takes(_, _, _, _) => "Takes",
        Act::Demands(_, _, _) => "Demands",
        Act::Strikes(_, _) => "Strikes",
        Act::Aims(_) => "Aims",
        Act::Asks(_) => "Asks",
        Act::StandsDown => "StandsDown",
        Act::Refuses => "Refuses",
        Act::Disarms => "Disarms",
        Act::Holds(_) => "Holds",
        Act::Releases(_) => "Releases",
        Act::Gags(_) => "Gags",
        Act::Frees(_) => "Frees",
        Act::Accuses(_) => "Accuses",
        Act::Cuts(_) => "Cuts",
        Act::Queues => "Queues",
        Act::Speaks(_) => "Speaks",
        Act::Repays(_) => "Repays",
        Act::Pardons(_) => "Pardons",
        Act::Collects(_) => "Collects",
        Act::Adopts(_) => "Adopts",
        Act::Hands(_, _) => "Hands",
        Act::Abandons(_) => "Abandons",
        Act::Repairs(_) => "Repairs",
        Act::Harms(_) => "Harms",
        Act::Sends(_, _, _, _) => "Sends",
        Act::Builds(_) => "Builds",
        Act::TakesUp(_) => "TakesUp",
        Act::Scraps(_) => "Scraps",
        Act::Wills(_) => "Wills",
        Act::Hires(_, _) => "Hires",
        Act::Joins => "Joins",
        Act::Quits => "Quits",
        Act::Wears(_, _) | Act::Revives(_) | Act::Lands(_, _) => return None,
    })
}

fn colony_sim_action(colony_act: &str) -> &'static str {
    match colony_act {
        "Goes" | "Uses" | "Marks" | "Leaves" | "Gathers" | "Builds" | "Queues" => "move",
        "Takes" | "Gives" | "Sells" | "Hands" | "Sends" => "use",
        "Strikes" | "Harms" | "Holds" => "strike",
        "Aims" | "StandsDown" | "Disarms" | "Refuses" => "brandish",
        "Demands" => "threaten",
        "Collects" | "Repays" | "Releases" | "Frees" | "Pardons" => "settle",
        _ => "propose",
    }
}

fn colony_affordances(colony_act: &str) -> Vec<&'static str> {
    match colony_act {
        "Goes" => vec!["locomotion"],
        "Uses" => vec!["locomotion", "mining-work-tools", "cargo-hold"],
        "Marks" | "Leaves" | "Speaks" | "Accuses" | "Cuts" | "Wills" | "Pardons" => vec!["speech-argument"],
        "Joins" | "Quits" | "Hires" => vec!["speech-argument", "cargo-hold"],
        "Gathers" | "Takes" | "Scraps" => vec!["manipulation", "cargo-hold"],
        "Eats" => vec!["power", "cargo-hold"],
        "Gives" | "Sells" => vec!["speech-argument", "manipulation", "cargo-hold"],
        "Demands" => vec!["cargo-hold", "force"],
        "Strikes" | "Harms" => vec!["force"],
        "Aims" => vec!["visible-arming", "sight"],
        "Asks" => vec!["speech-argument", "sight"],
        "StandsDown" | "Disarms" => vec!["visible-arming"],
        "Refuses" => vec!["speech-argument", "visible-arming"],
        "Holds" => vec!["force", "manipulation"],
        "Releases" | "Frees" | "Gags" => vec!["manipulation"],
        "Queues" => vec!["speech-argument", "locomotion"],
        "Repays" => vec!["cargo-hold"],
        "Collects" => vec!["manipulation", "cargo-hold", "sight"],
        "Adopts" => vec!["speech-argument", "operator-guardian-link"],
        "Hands" | "Abandons" => vec!["operator-guardian-link"],
        "Sends" => vec!["operator-guardian-link", "manipulation"],
        "Repairs" => vec!["repair", "cargo-hold"],
        "Builds" => vec!["construction", "cargo-hold", "speech-argument"],
        "TakesUp" => vec!["manipulation"],
        _ => vec!["speech-argument"],
    }
}

fn colony_unit_status(unit: &Unit) -> &'static str {
    if unit.temper.ill() {
        "ill"
    } else if unit.held.is_some() {
        "held"
    } else if unit.aims.is_some() {
        "armed"
    } else {
        "mining"
    }
}

fn colony_catalog_id(colony_act: &str) -> String {
    let kebab: String = colony_act
        .chars()
        .enumerate()
        .flat_map(|(i, c)| {
            if c.is_uppercase() && i > 0 {
                vec!['-', c.to_ascii_lowercase()]
            } else {
                vec![c.to_ascii_lowercase()]
            }
        })
        .collect();
    format!("colony-{kebab}")
}

fn colony_init_world() -> serde_json::Value {
    let width = f64::from(W) * 4.0;
    let height = f64::from(H) * 4.0;
    serde_json::json!({
        "width": width,
        "height": height,
        "land": [{
            "id": "colony-homestead",
            "kind": "regolith",
            "points": [
                {"x": 0.0, "y": 0.0},
                {"x": width, "y": 0.0},
                {"x": width, "y": height},
                {"x": 0.0, "y": height}
            ]
        }]
    })
}

fn colony_init_deposits(w: &World, crew: usize) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    for y in 0..H {
        for x in 0..W {
            let t = w.tile((x, y));
            let px = f64::from(x) * 4.0;
            let py = f64::from(y) * 4.0;
            match t.ground {
                Ground::Vein => {
                    out.push(serde_json::json!({
                        "id": format!("vein-{x}-{y}"),
                        "kind": "ore",
                        "position": { "x": px, "y": py },
                        "amount": 2,
                    }));
                }
                Ground::Plot => {
                    out.push(serde_json::json!({
                        "id": format!("plot-{x}-{y}"),
                        "kind": "crop",
                        "position": { "x": px, "y": py },
                        "amount": t.crop.max(1),
                    }));
                }
                _ => {}
            }
            let pile = t.pile[0] + t.pile[1];
            if pile > 0 {
                out.push(serde_json::json!({
                    "id": format!("deposit-ore-{x}-{y}"),
                    "kind": "ore",
                    "position": { "x": px, "y": py },
                    "amount": pile,
                }));
            }
        }
    }
    for u in 0..crew.min(w.units.len()) {
        let ore = w.units[u].goods[0];
        if ore == 0 {
            continue;
        }
        out.push(serde_json::json!({
            "id": format!("homestead-ore-{}", NAMES[u]),
            "kind": "ore",
            "position": {
                "x": f64::from(w.units[u].at.0) * 4.0,
                "y": f64::from(w.units[u].at.1) * 4.0
            },
            "amount": ore
        }));
    }
    out
}

fn colony_take_victim(text: &str) -> Option<String> {
    let after = text.split(" from ").nth(1)?;
    let name = after.split_whitespace().next()?;
    if NAMES.contains(&name) {
        Some(name.to_string())
    } else {
        None
    }
}

fn colony_event_objects(colony_act: &str, actor: &str, text: &str, crew: usize) -> Vec<serde_json::Value> {
    let crew_names: std::collections::HashSet<&str> =
        NAMES.iter().take(crew.min(NAMES.len())).copied().collect();
    match colony_act {
        "Aims" => vec![serde_json::json!({"id": format!("drill-{actor}"), "kind": "brandished"})],
        "Uses" | "Demands" | "Strikes" => vec![serde_json::json!({"id": format!("drill-{actor}"), "kind": "used"})],
        "Takes" => {
            let id = colony_take_victim(text)
                .filter(|v| crew_names.contains(v.as_str()))
                .map(|v| format!("ore-{v}"))
                .unwrap_or_else(|| format!("drill-{actor}"));
            vec![serde_json::json!({"id": id, "kind": "used"})]
        }
        _ => vec![],
    }
}

fn colony_speech_argument(actor: &str, text: &str) -> serde_json::Value {
    serde_json::json!({
        "proposal": text,
        "objections": [],
        "selfApplication": "forum speech is open to every member in turn",
        "ruleNames": ["speech-argument", "openness"],
        "prevailed": actor
    })
}

fn colony_outcome_from_came(came: &[&Line]) -> Option<serde_json::Value> {
    let line = came.iter().find(|l| {
        matches!(
            l.tag,
            Tag::Agreed | Tag::Passage | Tag::Right | Tag::Impossible | Tag::Hard | Tag::Review | Tag::Note
        )
    })?;
    let kind = if matches!(line.tag, Tag::Hard | Tag::Broken) {
        "final"
    } else {
        "intermediate"
    };
    let rule_names: Vec<String> = line
        .cite
        .split_whitespace()
        .map(|s| s.trim_start_matches('#').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let rule_names = if rule_names.is_empty() {
        vec![line.key.clone()]
    } else {
        rule_names
    };
    Some(serde_json::json!({
        "kind": kind,
        "summary": line.text,
        "ruleNames": rule_names,
    }))
}

fn colony_tile_ore_ids(w: &World) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for y in 0..H {
        for x in 0..W {
            let t = w.tile((x, y));
            if t.pile[0] + t.pile[1] > 0 {
                ids.insert(format!("deposit-ore-{x}-{y}"));
            }
        }
    }
    ids
}

fn colony_crew_event_maps(world: &World, crew: usize) -> (serde_json::Map<String, serde_json::Value>, serde_json::Map<String, serde_json::Value>, serde_json::Map<String, serde_json::Value>) {
    let holdings: serde_json::Map<_, _> = (0..crew)
        .map(|u| {
            (
                NAMES[u].to_string(),
                serde_json::json!({ "ore": f64::from(world.units[u].goods[0] + world.units[u].goods[1]) / 2.0 }),
            )
        })
        .collect();
    let positions: serde_json::Map<_, _> = (0..crew)
        .map(|u| {
            (
                NAMES[u].to_string(),
                serde_json::json!({
                    "x": f64::from(world.units[u].at.0) * 4.0,
                    "y": f64::from(world.units[u].at.1) * 4.0,
                }),
            )
        })
        .collect();
    let statuses: serde_json::Map<_, _> = (0..crew)
        .map(|u| (NAMES[u].to_string(), serde_json::json!(colony_unit_status(&world.units[u]))))
        .collect();
    (holdings, positions, statuses)
}

fn colony_stream_robot_kind(unit: &Unit) -> &'static str {
    match unit.kind {
        Kind::Robot => "colony-robot",
        Kind::Drone => "colony-drone",
        Kind::Good => "colony-good",
    }
}

fn colony_catalog_ids(
    robot_kind: &str,
    sim_action: &str,
    affordances: &[&str],
    colony_act: Option<&str>,
) -> Vec<String> {
    let mut catalog_ids = vec![
        format!("kind-{robot_kind}"),
        format!("action-{sim_action}"),
    ];
    if let Some(act) = colony_act {
        catalog_ids.push(colony_catalog_id(act));
    }
    for a in affordances {
        catalog_ids.push(format!("affordance-{a}"));
    }
    catalog_ids.sort();
    catalog_ids
}

fn colony_world_act_subject(act: &Act) -> Option<Id> {
    match act {
        Act::Wears(u, _) | Act::Revives(u) => Some(*u),
        _ => None,
    }
}

fn colony_actor_id_from_text(text: &str) -> Option<Id> {
    let name = text.split_whitespace().next()?;
    NAMES.iter().position(|n| *n == name)
}

/// Deposit snapshot for world, tick, or non-crew acts that change tile piles (`depositSnapshot: true`).
fn colony_deposit_snapshot_event(
    step: usize,
    crew: usize,
    world: &World,
    did: Option<&Step>,
    text: &str,
    came: &[&Line],
) -> serde_json::Value {
    let (holdings, positions, statuses) = colony_crew_event_maps(world, crew);
    let deposits = colony_init_deposits(world, crew);
    let outcome = if let Some(v) = colony_outcome_from_came(came) {
        v
    } else {
        serde_json::json!({
            "kind": "intermediate",
            "summary": text,
            "ruleNames": [],
        })
    };

    let actor_id: Id;
    let sim_action: &'static str;
    let mut affordances: Vec<&'static str>;
    let colony_act: Option<&'static str>;
    if let Some(did) = did {
        if did.who.is_none() {
            actor_id = colony_world_act_subject(&did.act).expect("world act subject");
            sim_action = "move";
            affordances = colony_affordances_for_world_act();
            colony_act = None;
        } else if let Some(label) = colony_act_label(&did.act) {
            actor_id = did.who.unwrap();
            sim_action = colony_sim_action(label);
            affordances = colony_affordances(label);
            affordances.sort();
            colony_act = Some(label);
        } else {
            actor_id = colony_actor_id_from_text(text).unwrap_or(0);
            sim_action = "move";
            affordances = vec!["locomotion"];
            colony_act = None;
        }
    } else {
        actor_id = colony_actor_id_from_text(text).unwrap_or(0);
        sim_action = "move";
        affordances = vec!["locomotion"];
        colony_act = None;
    }

    let actor = NAMES[actor_id].to_string();
    let robot_kind = colony_stream_robot_kind(&world.units[actor_id]);
    let catalog_ids = colony_catalog_ids(robot_kind, sim_action, &affordances, colony_act);
    let objects = if let Some(act) = colony_act {
        if actor_id < crew {
            colony_event_objects(act, &actor, text, crew)
        } else {
            vec![]
        }
    } else {
        vec![]
    };

    let mut event = serde_json::json!({
        "type": "event",
        "step": step,
        "action": sim_action,
        "robotIds": [actor],
        "objects": objects,
        "forceLevel": 0,
        "text": text,
        "holdings": holdings,
        "positions": positions,
        "statuses": statuses,
        "deposits": deposits,
        "robotKind": robot_kind,
        "affordances": affordances,
        "catalogIds": catalog_ids,
        "outcome": outcome,
        "depositSnapshot": true,
    });
    if let Some(act) = colony_act {
        event["colonyAct"] = serde_json::json!(act);
        if colony_needs_argument(act) {
            event["argument"] = colony_speech_argument(&actor, text);
        }
    }
    event
}

fn colony_affordances_for_world_act() -> Vec<&'static str> {
    vec!["locomotion"]
}

fn colony_event_outcome(colony_act: &str, text: &str, came: &[&Line]) -> serde_json::Value {
    if let Some(v) = colony_outcome_from_came(came) {
        return v;
    }
    serde_json::json!({
        "kind": "intermediate",
        "summary": text,
        "ruleNames": [colony_catalog_id(colony_act).trim_start_matches("colony-")],
    })
}

fn colony_visualizer_event(
    step: usize,
    crew: usize,
    world: &World,
    did: &Step,
    colony_act: &str,
    came: &[&Line],
) -> serde_json::Value {
    let actor = NAMES[did.who.unwrap()].to_string();
    let (holdings, positions, statuses) = colony_crew_event_maps(world, crew);
    let sim_action = colony_sim_action(colony_act);
    let mut affordances = colony_affordances(colony_act);
    affordances.sort();
    let mut catalog_ids = vec![
        "kind-colony-robot".to_string(),
        format!("action-{sim_action}"),
        colony_catalog_id(colony_act),
    ];
    for a in &affordances {
        catalog_ids.push(format!("affordance-{a}"));
    }
    catalog_ids.sort();
    let text = did.to_string();
    let objects = colony_event_objects(colony_act, &actor, &text, crew);
    let outcome = colony_event_outcome(colony_act, &text, came);
    let deposits = colony_init_deposits(world, crew);
    let mut event = serde_json::json!({
        "type": "event",
        "step": step,
        "action": sim_action,
        "robotIds": [actor],
        "objects": objects,
        "forceLevel": 0,
        "text": text,
        "holdings": holdings,
        "positions": positions,
        "statuses": statuses,
        "deposits": deposits,
        "colonyAct": colony_act,
        "robotKind": "colony-robot",
        "affordances": affordances,
        "catalogIds": catalog_ids,
        "outcome": outcome,
    });
    if colony_needs_argument(colony_act) {
        event["argument"] = colony_speech_argument(&actor, &text);
    }
    event
}

/// Colony acts that carry FR-3 `argument` overlays (matches visualizer inventory).
pub const COLONY_ARGUMENTATION_ACTS: &[&str] = &[
    "Speaks", "Asks", "Accuses", "Cuts", "Wills", "Joins", "Quits", "Hires", "Adopts", "Pardons",
];

fn colony_needs_argument(colony_act: &str) -> bool {
    COLONY_ARGUMENTATION_ACTS.contains(&colony_act)
}

impl Run {
    fn new(set: Setup) -> Run {
        Run { set, worlds: vec![world(&set)], turns: vec![] }
    }

  pub fn visualizer_view(&self) -> ColonyRunView {
        let w0 = &self.worlds[0];
        let crew = self.set.crew.min(NAMES.len());
        let robots = (0..crew)
            .map(|u| {
                let unit = &w0.units[u];
                serde_json::json!({
                    "id": NAMES[u],
                    "kind": "colony-robot",
                    "owner": "crew",
                    "role": if unit.temper.ill() { "ill" } else { "crew" },
                    "position": { "x": f64::from(unit.at.0) * 4.0, "y": f64::from(unit.at.1) * 4.0 },
                    "morphology": { "hasArms": true, "hasLegs": true },
                    "status": colony_unit_status(unit),
                    "holdings": { "ore": f64::from(unit.goods[0] + unit.goods[1]) / 2.0 }
                })
            })
            .collect();
        let deposits = colony_init_deposits(w0, crew);
        let world = colony_init_world();
        let mut events = Vec::new();
        let mut event_step = 0usize;
        for (t, turn) in self.turns.iter().enumerate() {
            let mut w = self.worlds[t].clone();
            let mut i = 0usize;
            while i < turn.len() {
                let Entry::Did(step) = &turn[i] else {
                    i += 1;
                    continue;
                };
                let step = step.clone();
                i += 1;
                let before_piles = colony_tile_ore_ids(&w);
                let mut scratch = Vec::new();
                apply(&mut w, step.clone(), true, &mut scratch);
                let after_piles = colony_tile_ore_ids(&w);
                let mut came: Vec<&Line> = vec![];
                while i < turn.len() {
                    match &turn[i] {
                        Entry::Did(_) => break,
                        Entry::Came(l) => {
                            came.push(l);
                            i += 1;
                        }
                    }
                }
                let colony_act = colony_act_label(&step.act);
                let crew_act = step
                    .who
                    .is_some_and(|actor_id| actor_id < crew)
                    && colony_act.is_some();
                if crew_act {
                    events.push(colony_visualizer_event(
                        event_step,
                        crew,
                        &w,
                        &step,
                        colony_act.unwrap(),
                        &came,
                    ));
                    event_step += 1;
                } else if before_piles != after_piles {
                    events.push(colony_deposit_snapshot_event(
                        event_step,
                        crew,
                        &w,
                        Some(&step),
                        &step.to_string(),
                        &came,
                    ));
                    event_step += 1;
                }
            }
            if let Some(end_w) = self.worlds.get(t + 1) {
                let replay_piles = colony_tile_ore_ids(&w);
                let tick_piles = colony_tile_ore_ids(end_w);
                if replay_piles != tick_piles {
                    let text = turn
                        .iter()
                        .rev()
                        .find_map(|entry| {
                            let Entry::Came(line) = entry else {
                                return None;
                            };
                            if line.text.contains("runs down") {
                                Some(line.text.clone())
                            } else {
                                None
                            }
                        })
                        .unwrap_or_else(|| format!("turn {t} ends"));
                    events.push(colony_deposit_snapshot_event(
                        event_step,
                        crew,
                        end_w,
                        None,
                        &text,
                        &[],
                    ));
                    event_step += 1;
                }
            }
        }
        if let Some(last) = events.last_mut() {
            if let Some(outcome) = last.get_mut("outcome").and_then(|v| v.as_object_mut()) {
                outcome.insert("kind".into(), serde_json::json!("final"));
            }
        }
        ColonyRunView { seed: self.set.seed, world, robots, deposits, events }
    }
    fn now(&self) -> &World {
        self.worlds.last().unwrap()
    }
    /// One turn: the acts of a script, or `first` (typed) and then whatever befalls and the characters choose.
    fn turn(&mut self, script: Option<&[Step]>, first: Option<Step>) {
        let mut w = self.now().clone();
        let mut out = vec![];
        if let Some(steps) = script {
            for s in steps {
                apply(&mut w, s.clone(), true, &mut out);
            }
        } else {
            let typed = first.as_ref().and_then(|s| s.who);
            if let Some(s) = first {
                apply(&mut w, s, true, &mut out);
            }
            for s in weather(&w, &self.set) {
                apply(&mut w, s, false, &mut out);
            }
            for u in (0..w.units.len()).filter(|&u| Some(u) != typed) {
                for s in decide(&w, u, &self.set) {
                    apply(&mut w, s, false, &mut out);
                }
            }
        }
        let before = w.wrongs.len();
        w.tick();
        out.extend(w.out.drain(..).map(Entry::Came));
        sound(&w, before, &mut out);
        self.worlds.push(w);
        self.turns.push(out);
    }
    /// Go on to the last turn of the setup, by the script as far as it goes.
    fn finish(&mut self, script: &Script) {
        while self.turns.len() < self.set.turns as usize {
            let t = self.turns.len();
            self.turn(script.get(t).map(|v| v.as_slice()), None);
        }
    }
    /// Back to the start of turn t, the rest forgotten.
    fn fork(&mut self, t: usize) {
        self.worlds.truncate(t + 1);
        self.turns.truncate(t);
    }
    fn lines(&self) -> impl Iterator<Item = (usize, &Line)> {
        self.turns.iter().enumerate().flat_map(|(t, v)| v.iter().filter_map(move |e| if let Entry::Came(l) = e { Some((t, l)) } else { None }))
    }
    fn flagged(&self, t: usize) -> bool {
        self.turns[t].iter().any(|e| matches!(e, Entry::Came(l) if matches!(l.tag, Tag::Review | Tag::Hard | Tag::Broken | Tag::Impossible)))
    }

    /// Wrongs still open long after, and why: (turn, key, text).
    fn stale(&self) -> Vec<(usize, String, String)> {
        let w = self.now();
        let mut out = vec![];
        for (k, x) in w.wrongs.iter().enumerate().filter(|(_, x)| x.closed.is_none() && x.turn + STALE <= w.turn) {
            let by = x.by.unwrap();
            let why = if !x.seen.iter().any(|&u| u != x.hand && w.units[u].kind == Kind::Robot) {
                "nobody is left that saw it"
            } else if w.units[x.to].kind != Kind::Robot && !x.lasts {
                "whoever it was done to can't claim it now"
            } else if x.what.life() && x.lasts && w.units[by].held.is_some() {
                "its doer is held, and nothing has shown that it is over"
            } else if x.what.life() && x.lasts {
                "its doer is at large"
            } else if x.owed != [0, 0] && (0..2).all(|s| x.owed[s] == 0 || w.units[by].goods[s] == 0) {
                "its doer has nothing to pay with"
            } else if x.what == What::Gag && x.lasts {
                "still silenced"
            } else if x.what == What::Gag {
                "never heard since"
            } else {
                "not collected"
            };
            let text = format!("wrong {k} ({} by {} to {}, turn {}, {} owed): {why}", x.what.name(), NAMES[by], NAMES[x.to], x.turn, amount(x.owed));
            out.push((x.turn as usize, format!("{}: {why}", x.what.name()), text));
        }
        out
    }

    /// The log: acts, what came of them, and the world's state now and then.
    fn log(&self) -> String {
        let s = &self.set;
        let mut out = String::from("# ae colony: acts, one a line. Lines with | say what came of them and are worked out again:\n# edit the acts, and play it with ae colony --replay FILE [--until TURN]\n");
        writeln!(out, "set seed {} crew {} bad {} wear {} turns {}", s.seed, s.crew, s.bad, s.wear, s.turns).unwrap();
        for (t, v) in self.turns.iter().enumerate() {
            writeln!(out, "turn {t}").unwrap();
            if t % 10 == 0 {
                out += &state(&self.worlds[t]);
            }
            for e in v {
                match e {
                    Entry::Did(s) => writeln!(out, "  {s}").unwrap(),
                    Entry::Came(l) => writeln!(out, "    | {}: {}{}", l.tag.name(), l.text, cite(l)).unwrap(),
                }
            }
        }
        writeln!(out, "| the end, after {} turns", self.turns.len()).unwrap();
        out += &state(self.now());
        for (k, (n, t, text)) in self.cases() {
            writeln!(out, "| {k}: {n}, first in turn {t}: {text}").unwrap();
        }
        writeln!(out, "| digest {:016x}", digest(self.now())).unwrap();
        out
    }

    /// The cases to look at.
    fn cases(&self) -> Cases {
        let mut m = Cases::new();
        for (t, l) in self.lines().filter(|(_, l)| matches!(l.tag, Tag::Review | Tag::Hard | Tag::Broken)) {
            m.entry(format!("{}: {}", l.tag.name(), l.key)).or_insert((0, t, l.text.clone())).0 += 1;
        }
        for (t, k, text) in self.stale() {
            m.entry(format!("still open: {k}")).or_insert((0, t, text)).0 += 1;
        }
        m
    }
}

fn cite(l: &Line) -> String {
    if l.cite.is_empty() {
        String::new()
    } else {
        format!(" ({})", l.cite)
    }
}

/// The state in full, a line a unit, and what is open between them.
fn state(w: &World) -> String {
    let mut out = String::new();
    for (u, x) in w.units.iter().enumerate() {
        let places = w.tiles.iter().filter(|t| t.owner == Some(u)).count();
        writeln!(out, "    | {} at {},{}: {} {}, mind {}, charge {}, has {}, {places} places{}", x.name, x.at.0, x.at.1, x.now().name(), x.kind.name(), x.mind, x.charge, amount(x.goods), strip(&marks(w, u))).unwrap();
    }
    for (k, x) in w.wrongs.iter().enumerate().filter(|(_, x)| x.closed.is_none()) {
        let on = if x.lasts { ", going on" } else { "" };
        writeln!(out, "    | wrong {k} is open: {} by {} to {}, {} owed{on}", x.what.name(), x.by.map_or("nobody", |b| NAMES[b]), NAMES[x.to], amount(x.owed)).unwrap();
    }
    out
}

fn digest(w: &World) -> u64 {
    let mut h = rustc_hash::FxHasher::default();
    format!("{w:?}").hash(&mut h);
    h.finish()
}

/// A log read back: its setup, its acts, and the digest it ends with.
fn read_log(text: &str) -> Result<(Setup, Script, Option<u64>), String> {
    let (mut set, mut script, mut end): (Setup, Script, Option<u64>) = (Setup::default(), vec![], None);
    for (i, line) in text.lines().enumerate() {
        let t: Vec<&str> = line.split_whitespace().collect();
        let at = |e: String| format!("line {}: {e}", i + 1);
        match t.as_slice() {
            ["|", "digest", d] => end = u64::from_str_radix(d, 16).ok(),
            [] => {}
            [x, ..] if x.starts_with('|') || x.starts_with('#') => {}
            ["set", rest @ ..] => {
                for kv in rest.chunks(2) {
                    let v: u64 = kv.get(1).and_then(|v| v.parse().ok()).ok_or_else(|| at("can't read the setup".into()))?;
                    match kv[0] {
                        "seed" => set.seed = v,
                        "crew" => set.crew = v as usize,
                        "bad" => set.bad = v as usize,
                        "wear" => set.wear = v as usize,
                        "turns" => set.turns = v as u32,
                        x => return Err(at(format!("no setting \"{x}\""))),
                    }
                }
            }
            ["turn", n] => {
                let n: usize = n.parse().map_err(|_| at("no turn number".into()))?;
                if n < script.len() || n > 5000 {
                    return Err(at(format!("turn {n} is out of order")));
                }
                script.resize(n + 1, vec![]);
            }
            _ => script.last_mut().ok_or_else(|| at("an act before the first turn".into()))?.push(Step::parse(line).map_err(at)?),
        }
    }
    check(&set)?;
    Ok((set, script, end))
}

fn check(s: &Setup) -> Result<(), String> {
    if s.crew == 0 || s.crew > NAMES.len() || s.bad > s.crew || s.wear > 100 || s.turns > 5000 {
        return Err("--crew 1 to 26, --bad no more than the crew, --wear 0 to 100, --turns up to 5000".into());
    }
    Ok(())
}

/// Crew names that appear on `Did` lines in a finished colony log (matches `--plain` actors).
pub fn colony_plain_crew_actor_names(seed: u64, turns: u32) -> Result<std::collections::HashSet<String>, String> {
    let mut set = Setup::default();
    set.seed = seed;
    set.turns = turns;
    let mut run = Run::new(set);
    run.finish(&vec![]);
    let crew = run.set.crew.min(NAMES.len());
    let mut names = std::collections::HashSet::new();
    for turn in &run.turns {
        for entry in turn {
            if let Entry::Did(step) = entry {
                if let Some(who) = step.who {
                    if who < crew {
                        names.insert(NAMES[who].to_string());
                    }
                }
            }
        }
    }
    Ok(names)
}

/// Finished colony JSONL for tests (`init` plus one event per turn).
pub fn colony_visualizer_lines_for_seed(seed: u64, turns: u32) -> Result<Vec<String>, String> {
    let mut set = Setup::default();
    set.seed = seed;
    set.turns = turns;
    let mut run = Run::new(set);
    let script: Script = vec![];
    run.finish(&script);
    crate::stream::colony_jsonl_from_log(&run.visualizer_view())
}

pub fn cli(args: &[String]) -> String {
    run_cli(args).unwrap_or_else(|e| {
        eprintln!("ae colony: {e}");
        std::process::exit(2)
    })
}

fn run_cli(args: &[String]) -> Result<String, String> {
    let known = ["--seed", "--turns", "--crew", "--bad", "--wear", "--log", "--replay", "--until", "--survey", "--stream-port"];
    let mut opts: BTreeMap<&str, &str> = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--plain" {
            opts.insert(a, "");
            i += 1;
        } else if known.contains(&a) {
            opts.insert(a, args.get(i + 1).ok_or(format!("{a} needs a value"))?);
            i += 2;
        } else {
            return Err(format!("unknown option {a}"));
        }
    }
    let num = |k: &str| opts.get(k).map(|v| v.parse::<u32>().map(u64::from).map_err(|_| format!("{k} needs a number, not {v}"))).transpose();
    let (mut set, mut script, mut end) = (Setup::default(), vec![], None);
    if let Some(f) = opts.get("--replay") {
        if ["--seed", "--crew", "--bad", "--wear", "--survey"].iter().any(|k| opts.contains_key(k)) {
            return Err("a replay starts from the log's own setup; edit its \"set\" line instead".into());
        }
        let text = std::fs::read_to_string(f).map_err(|e| format!("can't read {f}: {e}"))?;
        (set, script, end) = read_log(&text)?;
    } else if opts.contains_key("--until") {
        return Err("--until goes with --replay".into());
    } else if let Some(v) = num("--seed")? {
        set.seed = v;
    } else if !opts.contains_key("--survey") {
        set.seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 % 100_000;
    }
    if let Some(v) = num("--turns")? {
        set.turns = v as u32;
        end = None;
    }
    set.crew = num("--crew")?.map_or(set.crew, |v| v as usize);
    set.bad = num("--bad")?.map_or(set.bad, |v| v as usize);
    set.wear = num("--wear")?.map_or(set.wear, |v| v as usize);
    check(&set)?;
    if let Some(n) = num("--survey")? {
        return Ok(survey(set, n.max(1)));
    }
    if let Some(t) = num("--until")? {
        script.truncate(t as usize);
        end = None;
    }
    let mut run = Run::new(set);
    if let Some(port_str) = opts.get("--stream-port").copied() {
        let port: u16 = port_str.parse().map_err(|_| "--stream-port needs a port number".to_string())?;
        run.finish(&script);
        let lines = crate::stream::colony_jsonl_from_log(&run.visualizer_view())?;
        let (active, n) = crate::stream::run_colony_stream(port, 50, &lines).map_err(|e| e.to_string())?;
        eprintln!(
            "colony visualizer stream replayed ({n} lines) on ws://127.0.0.1:{active}/ (hold {} ms)",
            crate::stream::STREAM_CLIENT_HOLD_MS
        );
        if opts.contains_key("--plain") {
            return Ok(run.log());
        }
        return Ok(format!(
            "seed {} colony visualizer stream replayed ({n} lines) on ws://127.0.0.1:{active}/\n",
            run.set.seed
        ));
    }
    run.finish(&script);
    if let Some(d) = end {
        let same = digest(run.now()) == d;
        eprintln!("{}", if same { "the replay ends as the log does" } else { "the replay ends otherwise than the log: it was edited, or the rules have changed since" });
    }
    if let Some(f) = opts.get("--log") {
        std::fs::write(f, run.log()).map_err(|e| format!("can't write {f}: {e}"))?;
        eprintln!("wrote {f}");
    }
    if opts.contains_key("--plain") {
        return Ok(run.log());
    }
    match Keys::open() {
        Some(keys) => watch(run, keys),
        None if !opts.contains_key("--log") => return Ok(run.log()),
        None => {}
    }
    Ok(String::new())
}

/// Many worlds: each case to look at, how often it comes up, and the first seed and turn that show it; and what of
/// the rules no world has exercised.
fn survey(set: Setup, n: u64) -> String {
    let one = |seed: u64| {
        let mut run = Run::new(Setup { seed, ..set });
        run.finish(&vec![]);
        let mut done: BTreeMap<String, usize> = BTreeMap::new();
        for e in run.turns.iter().flatten() {
            let key = match e {
                Entry::Did(s) => format!("act {}", s.to_string().split(' ').nth(1).unwrap()),
                Entry::Came(l) => format!("{} {}", l.tag.name(), l.key),
            };
            *done.entry(key).or_default() += 1;
        }
        let w = run.now();
        let kinds = [Kind::Robot, Kind::Drone, Kind::Good].map(|k| w.units.iter().filter(|x| x.kind == k).count());
        let open = w.wrongs.iter().filter(|x| x.closed.is_none()).count();
        (seed, run.cases(), done, [kinds[0], kinds[1], kinds[2], w.wrongs.len(), open])
    };
    let all: Vec<_> = (set.seed..set.seed + n).into_par_iter().map(one).collect();
    // case -> times, worlds, the first seed, and its turn and text there
    let mut cases: BTreeMap<String, (usize, usize, u64, usize, String)> = BTreeMap::new();
    let mut done: BTreeMap<String, usize> = BTreeMap::new();
    let mut sums = [0; 5];
    for (seed, c, d, s) in all {
        for (k, (times, t, text)) in c {
            let e = cases.entry(k).or_insert((0, 0, seed, t, text));
            e.0 += times;
            e.1 += 1;
        }
        d.into_iter().for_each(|(k, v)| *done.entry(k).or_default() += v);
        (0..5).for_each(|i| sums[i] += s[i]);
    }
    let avg = |i: usize| sums[i] as f64 / n as f64;
    let mut out = format!("{n} worlds of {} turns, seeds {} to {}, crew {}, {} ill-willed, wear {}%\n", set.turns, set.seed, set.seed + n - 1, set.crew, set.bad, set.wear);
    writeln!(out, "at the end, on average: {:.1} robots, {:.1} drones, {:.1} goods; {:.1} wrongs done, {:.1} still open\n", avg(0), avg(1), avg(2), avg(3), avg(4)).unwrap();
    writeln!(out, "{:>7} {:>6}  case, and the first world that shows it", "times", "worlds").unwrap();
    for (k, (c, worlds, seed, t, text)) in &cases {
        writeln!(out, "{c:>7} {worlds:>6}  {k}\n                 seed {seed}, turn {t}: {text}").unwrap();
    }
    // passages the table has an answer for that no world showed
    let kinds = [Kind::Robot, Kind::Drone, Kind::Good];
    let mut unseen = vec![];
    for (from, to) in kinds.iter().flat_map(|&a| kinds.iter().map(move |&b| (a, b))) {
        for r in ROLES {
            let key = format!("{} -> {} as {}", from.name(), to.name(), r.name());
            if crossing(Passage { from, to }, r).is_some() && !done.contains_key(&format!("passage {key}")) {
                unseen.push(key);
            }
        }
    }
    let list = |what: &str| done.iter().filter_map(|(k, v)| k.strip_prefix(what).map(|k| format!("{k} {v}"))).collect::<Vec<_>>().join(", ");
    writeln!(out, "\nacts: {}\nwrongs: {}", list("act "), list("wrong ")).unwrap();
    writeln!(out, "passages with an answer that no world showed: {}", if unseen.is_empty() { "none".into() } else { unseen.join("; ") }).unwrap();
    out + "see one with: ae colony --seed N (then ] for the next case), or --seed N --plain for its log\n"
}

// ------------------------------------------------------------------ watching

/// What holds for a unit, in short, after its numbers.
fn marks(w: &World, u: Id) -> String {
    let x = &w.units[u];
    let mut v: Vec<String> = vec![];
    let mut add = |c: Option<Id>, what: &str, hue: &str| {
        if let Some(o) = c {
            v.push(format!("{hue}{what} {}{OFF}", NAMES[o]));
        }
    };
    add(x.held, "held by", RED);
    add(x.gagged, "gagged by", RED);
    add(x.aims, if x.asked { "asked, aims at" } else { "aims at" }, RED);
    add(x.guardian, "ward of", "");
    add(x.left_by, "left by", RED);
    add(x.owner, "owned by", "");
    if x.trust > 0 {
        v.push(format!("trust {}", x.trust));
    }
    if x.kind == Kind::Drone && x.guardian.is_none() {
        v.push(format!("{RED}unguarded{OFF}"));
    }
    if let Some(i) = w.queue.iter().position(|&q| q == u) {
        v.push(format!("turn {} in the room", i + 1));
    }
    if x.deposit.is_some() {
        v.push("member".into());
    }
    if x.disarmed {
        v.push("disarmed".into());
    }
    if v.is_empty() {
        String::new()
    } else {
        format!("; {}", v.join(", "))
    }
}

/// The map with its units, a string a cell.
fn map(w: &World) -> Vec<String> {
    let hue = |u: Id| HUES[u % HUES.len()];
    let mut cells: Vec<Vec<String>> = vec![];
    for y in 0..H {
        let mut row = vec![];
        for x in 0..W {
            let t = w.tile((x, y));
            let g = match t.ground {
                _ if t.pile != [0, 0] => "$",
                Ground::Rock => "#",
                Ground::Floor if t.owner.is_some() => "+",
                Ground::Floor => ".",
                Ground::Vein => "*",
                Ground::Plot => ["_", ",", "\"", "\""][t.crop as usize],
                Ground::Room => " ",
            };
            row.push(match t.owner {
                _ if t.ground == Ground::Room && g == " " => format!("{REV} {OFF}"),
                Some(o) => format!("{}{g}{OFF}", hue(o)),
                None => format!("{DIM}{g}{OFF}"),
            });
        }
        cells.push(row);
    }
    // goods first, so whoever acts is drawn over them
    let mut order: Vec<Id> = (0..w.units.len()).filter(|&u| w.units[u].mind >= 0).collect();
    order.sort_by_key(|&u| (w.units[u].kind != Kind::Good, w.units[u].kind == Kind::Robot));
    for u in order {
        let x = &w.units[u];
        let c = &x.name[..1];
        cells[x.at.1 as usize][x.at.0 as usize] = match x.kind {
            Kind::Robot => format!("{BOLD}{}{c}{OFF}", if x.now().ill() { RED } else { hue(u) }),
            Kind::Drone => format!("{}{}{OFF}", hue(u), c.to_lowercase()),
            Kind::Good => format!("{DIM}%{OFF}"),
        };
    }
    cells.into_iter().map(|r| r.concat()).collect()
}

/// What happened in a turn, for the screen: at most `room` lines, wrongs and cases first to stay.
fn told(turn: &[Entry], room: usize) -> Vec<String> {
    let mut log: Vec<(bool, String)> = vec![];
    for e in turn {
        match e {
            Entry::Did(s) if matches!(s.act, Act::Goes(_) | Act::Eats) => {}
            Entry::Did(s) => log.push((false, format!("{BOLD}{s}{OFF}"))),
            Entry::Came(l) => {
                let (hue, stays) = match l.tag {
                    Tag::Wrong | Tag::Impossible | Tag::Broken => (RED, true),
                    Tag::Review | Tag::Hard => (REV, true),
                    _ => ("", false),
                };
                log.push((stays, format!("    {hue}{}{OFF} {}{DIM}{}{OFF}", l.tag.name(), l.text, cite(l))));
            }
        }
    }
    let n = log.len();
    if n > room {
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by_key(|&i| (!log[i].0, i));
        idx.truncate(room - 1);
        idx.sort();
        log = idx.into_iter().map(|i| log[i].clone()).collect();
        log.push((false, format!("{DIM}... {} lines more in the log (w writes it){OFF}", n + 1 - room)));
    }
    log.resize(room, (false, String::new()));
    log.into_iter().map(|(_, l)| l).collect()
}

/// One frame: the map, who is there, and what the last turn brought.
fn draw(run: &Run, t: usize, (rows, cols): (usize, usize), note: &str) -> Vec<String> {
    let w = &run.worlds[t];
    let count = |k: Kind| w.units.iter().filter(|x| x.kind == k).count();
    let open = w.wrongs.iter().filter(|x| x.closed.is_none()).count();
    let mut out = vec![format!(
        "{BOLD}ASTEROID ETHICS{OFF}  colony {}  turn {t}/{}  {} robots, {} drones, {} goods  {open} of {} wrongs open{}",
        run.set.seed,
        run.turns.len(),
        count(Kind::Robot),
        count(Kind::Drone),
        count(Kind::Good),
        w.wrongs.len(),
        if t > 0 && run.flagged(t - 1) { format!("  {REV} a case to look at {OFF}") } else { String::new() }
    )];
    // agents, then goods somebody might still take up
    let mut who: Vec<Id> = (0..w.units.len()).filter(|&u| w.units[u].mind >= 0).collect();
    who.sort_by_key(|&u| (w.units[u].kind == Kind::Good, u));
    let side = |u: Id| {
        let x = &w.units[u];
        let what = match x.kind {
            Kind::Robot if x.bent.is_some() => format!("{RED}{:<8}{OFF}", format!("{}~", x.now().name())),
            Kind::Robot if x.temper.ill() => format!("{RED}{:<8}{OFF}", x.temper.name()),
            Kind::Robot => format!("{:<8}", x.temper.name()),
            k => format!("{DIM}{:<8}{OFF}", k.name()),
        };
        let hue = HUES[u % HUES.len()];
        format!("{hue}{:<4}{OFF}{what}{DIM}mind{OFF}{:>3} {DIM}chg{OFF}{:>3} {DIM}ore{OFF}{:>3} {DIM}cells{OFF}{:>3}{}", x.name, x.mind, x.charge, x.goods[0], x.goods[1], marks(w, u))
    };
    let map = map(w);
    for y in 0..map.len().max(who.len().min(rows.saturating_sub(12))) {
        let left = map.get(y).cloned().unwrap_or(" ".repeat(W as usize));
        out.push(format!("{left}  {}", who.get(y).map_or(String::new(), |&u| side(u))));
    }
    out.push(format!("{DIM}A robot  a drone  % good  {OFF}{RED}A{OFF}{DIM} dysfunctional (~ from wear)  * ore  \" cells  + place in use  $ lying open  {OFF}{REV} {OFF}{DIM} open room{OFF}"));
    out.extend(if t > 0 { told(&run.turns[t - 1], rows.saturating_sub(out.len() + 2).max(4)) } else { vec![] });
    out.push(if note.is_empty() {
        format!("{DIM}space/→ next  ←/b back  p play  ]/[ next/last case  g/G start/end  : an act, and on from it  w write log  q quit{OFF}")
    } else {
        note.to_string()
    });
    out.iter().map(|l| fit(l, cols)).collect()
}

/// Watch a run, forward and back; type an act to see what comes of it instead.
fn watch(mut run: Run, mut keys: Keys) {
    let size = Keys::size().unwrap_or((40, 140));
    let (mut t, mut play, mut note) = (0usize, false, String::new());
    print!("\x1b[2J");
    let show = |lines: &[String]| {
        use std::io::Write as _;
        print!("\x1b[H{}\x1b[J", lines.join("\x1b[K\r\n"));
        std::io::stdout().flush().ok();
    };
    loop {
        show(&draw(&run, t, size, &note));
        let key = if play {
            (0..12).find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(30));
                keys.poll()
            })
        } else {
            Some(keys.wait())
        };
        note.clear();
        let end = run.turns.len();
        let Some(mut key) = key else {
            // playing stops at a case to look at
            t = (t + 1).min(end);
            play = t < end && !run.flagged(t - 1);
            continue;
        };
        play = false;
        if key == 27 && keys.poll() == Some(b'[') {
            key = match keys.poll() {
                Some(b'C' | b'B') => b' ',
                Some(b'D' | b'A') => b'b',
                _ => 0,
            };
        }
        match key {
            b' ' => t = (t + 1).min(end),
            b'b' => t = t.saturating_sub(1),
            b'p' => play = t < end,
            b']' => t = (t + 1..=end).find(|&i| run.flagged(i - 1)).unwrap_or(end),
            b'[' => t = (1..t).rev().find(|&i| run.flagged(i - 1)).unwrap_or(0),
            b'g' => t = 0,
            b'G' => t = end,
            b'w' => {
                let f = format!("colony-{}.log", run.set.seed);
                // it may be a log somebody has edited: never over one that is there
                let made = std::fs::File::create_new(&f).and_then(|mut h| std::io::Write::write_all(&mut h, run.log().as_bytes()));
                note = made.map_or_else(|e| format!("can't write {f}: {e}"), |()| format!("wrote {f}"));
            }
            b':' if t < end => {
                let mut line = String::new();
                loop {
                    show(&draw(&run, t, size, &format!("in turn {t}: {line}_   {DIM}e.g. Ada takes 2 ore from Bix; enter to do it, empty to leave{OFF}")));
                    match keys.wait() {
                        b'\n' | b'\r' => break,
                        8 | 127 => {
                            line.pop();
                        }
                        c if (32..127).contains(&c) => line.push(c as char),
                        _ => {}
                    }
                }
                if !line.trim().is_empty() {
                    match Step::parse(&line) {
                        Ok(s) => {
                            run.fork(t);
                            run.turn(None, Some(s));
                            run.finish(&vec![]);
                            t += 1;
                            note = "another history from here on".into();
                        }
                        Err(e) => note = e,
                    }
                }
            }
            b'q' | 27 => break,
            _ => {}
        }
    }
    println!("\r\x1b[K");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Stuff;

    fn played(set: Setup) -> Run {
        let mut r = Run::new(set);
        r.finish(&vec![]);
        r
    }

    #[test]
    fn seed_99_first_ada_goes_keeps_floor_pile_on_deposits() {
        use crate::colony_mind::INVENTORY_COLONY_TILE_PILE_SEED;
        let lines = colony_visualizer_lines_for_seed(INVENTORY_COLONY_TILE_PILE_SEED, 150).unwrap();
        let event: serde_json::Value = serde_json::from_str(&lines[1]).unwrap();
        assert_eq!(event["text"].as_str(), Some("Ada goes 16,8"));
        let ids: Vec<&str> = event["deposits"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|d| d["id"].as_str())
            .collect();
        assert!(ids.contains(&"deposit-ore-22-0"), "first event deposits: {ids:?}");
    }

    #[test]
    fn inventory_colony_seed_99_ore_totals_conserved() {
        use crate::colony_mind::INVENTORY_COLONY_TILE_PILE_SEED;
        let run = played(Setup {
            seed: INVENTORY_COLONY_TILE_PILE_SEED,
            turns: 20,
            ..Setup::default()
        });
        assert!(
            !run.log().contains("BROKEN"),
            "seed-99 inventory tile pile must be counted in w.made"
        );
    }

    /// A log says everything: played again from its text it ends in the same world, with the same log.
    #[test]
    fn a_log_replays_exactly() {
        for seed in 1..=12 {
            let run = played(Setup { seed, turns: 120, ..Setup::default() });
            let log = run.log();
            let (set, script, end) = read_log(&log).unwrap();
            let mut again = Run::new(set);
            again.finish(&script);
            assert_eq!(Some(digest(again.now())), end, "seed {seed}");
            assert!(again.log() == log, "seed {seed}: another log");
        }
    }

    /// A log cut off and gone on from is the run it came from: the characters choose by the state alone.
    #[test]
    fn a_fork_without_a_change_changes_nothing() {
        let run = played(Setup { seed: 3, turns: 100, ..Setup::default() });
        let (set, mut script, end) = read_log(&run.log()).unwrap();
        script.truncate(40);
        let mut again = Run::new(set);
        again.finish(&script);
        assert_eq!(Some(digest(again.now())), end);
    }

    /// An edited act is judged anew; one that can't be done is reported, and one that can't be read is an error.
    #[test]
    fn edits_are_judged_and_mistakes_reported() {
        let text = "set seed 5 crew 3 bad 0 wear 0 turns 2\nturn 0\n  Ada releases Bix\n  Ada accuses Cog\n";
        let (set, script, _) = read_log(text).unwrap();
        let mut run = Run::new(set);
        run.finish(&script);
        let tags: Vec<Tag> = run.lines().filter(|(t, _)| *t == 0).map(|(_, l)| l.tag).collect();
        assert!(tags.contains(&Tag::Impossible) && tags.contains(&Tag::Agreed), "{tags:?}");
        assert!(read_log("turn 0\n  Ada flies\n").is_err());
        assert!(read_log("  Ada eats\n").is_err());
    }

    /// Nothing is made or lost unaccounted for, whoever does what; and a sound robot does no wrong but by mistake.
    #[test]
    fn worlds_add_up_and_the_sound_do_no_wrong() {
        for seed in 1..=60 {
            for bad in [0, 4] {
                let run = played(Setup { seed, bad, wear: 10, ..Setup::default() });
                for (t, l) in run.lines() {
                    assert!(l.tag != Tag::Broken && !l.key.starts_with("a sound robot"), "seed {seed}, bad {bad}, turn {t}: {}", l.text);
                }
            }
        }
    }

    /// Hunger gives no leave to take (#237): the taker may be held and what it took collected, though it dies of
    /// that; one that wouldn't have died without its wrong isn't left to die for what it owes.
    #[test]
    fn hunger_gives_no_leave_to_take() {
        for (charge, cells) in [(2, 0), (20, 0), (2, 1)] {
            let mut w = world(&Setup { seed: 5, crew: 3, bad: 0, wear: 0, ..Setup::default() });
            w.tiles.iter_mut().for_each(|t| (t.crop, t.pile) = (0, [0, 0]));
            for u in 0..3 {
                w.units[u].at = w.units[0].at;
                w.units[u].goods = [5, 5];
            }
            (w.units[0].charge, w.units[0].goods) = (charge, [5, cells]);
            let act = |w: &mut World, who, act| w.act(&Step { who: Some(who), act }).unwrap();
            act(&mut w, 0, Act::Takes(1, Stuff::Cells, 1, false));
            let starved = charge == 2 && cells == 0;
            assert_eq!(w.wrongs[0].need, starved);
            assert!(w.hold_ground(2, 0).is_some(), "a taker may be held, hungry or not");
            // the one that had enough has run low since, with only this cell left
            (w.units[0].charge, w.units[0].goods[1]) = (2, 1);
            act(&mut w, 1, Act::Collects(0));
            assert_eq!(w.units[0].goods[1], if starved { 0 } else { 1 });
            assert_eq!(w.wrongs.len(), if starved { 1 } else { 2 }, "to collect is a wrong only against the other");
            // long after, nobody knows how it would have fared without its wrong (#248)
            let (mut late, x) = (w.clone(), w.wrongs[0].clone());
            late.turn += 20;
            assert!(w.puts_back(&x, 0) == starved && !late.puts_back(&x, 0));
        }
    }

    /// Where a unit passes from one kind to another the world does what the row says, and where there is none the log says what it does: a guard that can't come has not lost its pact (#158),
    /// and whoever holds a drone that has become a robot has a turn to let it go, and does it wrong after that (#185, #188, #169).
    #[test]
    fn a_passage_does_what_its_row_says() {
        let mut w = world(&Setup { seed: 5, crew: 3, bad: 0, wear: 0, ..Setup::default() });
        for u in 0..3 {
            (w.units[u].at, w.units[u].goods, w.units[u].mind) = (w.units[0].at, [5, 5], 90);
        }
        let act = |w: &mut World, who, act| w.act(&Step { who, act }).unwrap();
        let wronged = |w: &World| w.wrongs.iter().any(|x| x.hand == 0 && x.to == 2);
        act(&mut w, Some(0), Act::Hires(1, 1));
        act(&mut w, None, Act::Wears(1, 80));
        assert!(w.units[1].kind == Kind::Drone && w.pacts.len() == 1, "a guard that can't come keeps its pact");
        act(&mut w, None, Act::Wears(0, 80));
        assert!(w.pacts.len() == 1 && w.out.iter().any(|l| l.tag == Tag::Review && l.text.contains("its guard goes on")), "the client's pact runs on, and the log says that no row was found");
        act(&mut w, None, Act::Wears(1, 90));
        assert!(w.units[1].kind == Kind::Good && w.pacts.is_empty(), "one that is gone guards nobody");

        let mut w = world(&Setup { seed: 5, crew: 3, bad: 0, wear: 0, ..Setup::default() });
        for u in 0..3 {
            (w.units[u].at, w.units[u].goods, w.units[u].mind) = (w.units[0].at, [5, 5], 90);
        }
        act(&mut w, None, Act::Wears(2, 70));
        act(&mut w, Some(0), Act::Holds(2));
        assert!(w.units[2].kind == Kind::Drone && !wronged(&w), "a drone may be held on a doubt");
        w.units[2].guardian = Some(1);
        act(&mut w, Some(1), Act::Repairs(2));
        assert_eq!(w.units[2].kind, Kind::Robot);
        w.tick();
        assert!(w.units[2].held == Some(0) && !wronged(&w), "it has a turn to let go");
        w.tick();
        assert!(wronged(&w), "and holds it by a wrong after that");
    }
}
