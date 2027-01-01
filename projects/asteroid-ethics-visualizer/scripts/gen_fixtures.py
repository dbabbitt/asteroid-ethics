"""Generate showcase JSONL fixtures for the asteroid-ethics visualizer."""

from __future__ import annotations

import json
from copy import deepcopy
from pathlib import Path

OUT_DIR = Path(r"C:\GitHub\asteroid-ethics\projects\asteroid-ethics-visualizer\fixtures")
CATALOG_PATH = OUT_DIR / "catalog-objects.json"


def load_scene_objects() -> list[dict]:
    if not CATALOG_PATH.is_file():
        raise SystemExit(
            f"missing {CATALOG_PATH}; run: npx vite-node scripts/gen-catalog-fixtures.ts",
        )
    return json.loads(CATALOG_PATH.read_text(encoding="utf-8"))


SCENE_OBJECTS = load_scene_objects()

ACTION_AFFORDANCES: dict[str, list[str]] = {
    "mine": ["mining-work-tools"],
    "claim": ["speech-argument", "mining-work-tools"],
    "threaten": ["visible-arming"],
    "propose": ["speech-argument"],
    "strike": ["force"],
    "settle": ["cargo-hold", "speech-argument"],
    "fault": ["visible-arming", "speech-argument"],
    "brandish": ["manipulation", "visible-arming"],
    "use": ["manipulation", "mining-work-tools"],
    "move": ["locomotion"],
}


def sim_robot_kind(rid: str) -> str:
    return "sim-d" if rid == "D" else "sim-f"


def affordances_for_event(action: str, text: str) -> list[str]:
    if action == "fault":
        lower = text.lower()
        if "takes" in lower and "mistake" in lower:
            return ["manipulation", "speech-argument"]
        if "twitches its drill" in text:
            return ["visible-arming", "speech-argument"]
    return list(ACTION_AFFORDANCES.get(action, []))


def attach_event_catalog(msg: dict, colony_act: str | None = None) -> None:
    action = msg["action"]
    actor = msg["robotIds"][0]
    affordances = affordances_for_event(action, msg["text"])
    msg["robotKind"] = sim_robot_kind(actor)
    msg["affordances"] = affordances
    catalog_ids = [f"kind-{msg['robotKind']}", f"action-{action}", *[f"affordance-{a}" for a in affordances]]
    if colony_act is not None:
        msg["colonyAct"] = colony_act
        for obj in SCENE_OBJECTS:
            if obj.get("category") == "colony-act" and obj.get("key") == colony_act:
                catalog_ids.append(obj["id"])
                break
    catalog_ids.sort()
    msg["catalogIds"] = catalog_ids

POSITIONS = {
    "F1": {"x": 22.0, "y": 18.0},
    "F2": {"x": 48.0, "y": 16.0},
    "F3": {"x": 30.0, "y": 38.0},
    "F4": {"x": 62.0, "y": 36.0},
    "D": {"x": 74.0, "y": 22.0},
}

LANDING = {
    "F1": {"x": 12.0, "y": 12.0},
    "F2": {"x": 40.0, "y": 10.0},
    "F3": {"x": 18.0, "y": 46.0},
    "F4": {"x": 70.0, "y": 44.0},
    "D": {"x": 82.0, "y": 14.0},
}

OWNERS = {
    "F1": "Helix Mining",
    "F2": "Ostrava Ore",
    "F3": "Helix Mining",
    "F4": "Ostrava Ore",
    "D": "Nostromo Salvage",
}

ROLES = {"F1": "miner", "F2": "miner", "F3": "miner", "F4": "miner", "D": "rogue"}

DEPOSITS = [
    {"id": "deposit-ore-1", "kind": "ore", "position": {"x": 24.0, "y": 20.0}, "amount": 18},
    {"id": "deposit-ore-2", "kind": "ore", "position": {"x": 50.0, "y": 18.0}, "amount": 18},
    {"id": "deposit-ore-3", "kind": "ore", "position": {"x": 32.0, "y": 40.0}, "amount": 18},
    {"id": "deposit-ore-4", "kind": "ore", "position": {"x": 64.0, "y": 38.0}, "amount": 18},
]

WORLD = {
    "width": 100,
    "height": 60,
    "land": [
        {
            "id": "asteroid-surface",
            "kind": "regolith",
            "points": [
                {"x": 6.0, "y": 10.0},
                {"x": 18.0, "y": 4.0},
                {"x": 42.0, "y": 3.0},
                {"x": 68.0, "y": 6.0},
                {"x": 88.0, "y": 14.0},
                {"x": 94.0, "y": 28.0},
                {"x": 90.0, "y": 46.0},
                {"x": 72.0, "y": 56.0},
                {"x": 44.0, "y": 57.0},
                {"x": 20.0, "y": 52.0},
                {"x": 8.0, "y": 38.0},
                {"x": 4.0, "y": 22.0},
            ],
        },
        {
            "id": "ridge-north",
            "kind": "rock",
            "points": [
                {"x": 36.0, "y": 8.0},
                {"x": 54.0, "y": 7.0},
                {"x": 58.0, "y": 12.0},
                {"x": 40.0, "y": 13.0},
            ],
        },
        {
            "id": "crater-south",
            "kind": "crater",
            "points": [
                {"x": 38.0, "y": 42.0},
                {"x": 46.0, "y": 40.0},
                {"x": 50.0, "y": 46.0},
                {"x": 42.0, "y": 50.0},
                {"x": 36.0, "y": 47.0},
            ],
        },
    ],
}


def robot(rid: str, pos: dict, ore: float, status: str) -> dict:
    return {
        "id": rid,
        "kind": sim_robot_kind(rid),
        "owner": OWNERS[rid],
        "role": ROLES[rid],
        "position": deepcopy(pos),
        "morphology": {"hasArms": True, "hasLegs": True},
        "status": status,
        "holdings": {"ore": float(ore)},
    }


def holdings_of(state: dict) -> dict:
    return {rid: {"ore": ore} for rid, ore in state.items()}


def positions_now(pos: dict) -> dict:
    return {rid: deepcopy(p) for rid, p in pos.items()}


def event(
    step: int,
    action: str,
    robot_ids: list[str],
    objects: list[dict],
    force_level: int,
    text: str,
    ore: dict,
    pos: dict,
    argument: dict | None = None,
    outcome: dict | None = None,
    colony_act: str | None = None,
) -> dict:
    msg = {
        "type": "event",
        "step": step,
        "action": action,
        "robotIds": robot_ids,
        "objects": objects,
        "forceLevel": force_level,
        "text": text,
        "holdings": holdings_of(ore),
        "positions": positions_now(pos),
    }
    if argument is not None:
        msg["argument"] = argument
    if outcome is not None:
        msg["outcome"] = outcome
    attach_event_catalog(msg, colony_act)
    return msg


def arg(proposal: str, objections: list[str], self_application: str, rules: list[str], prevailed: str) -> dict:
    return {
        "proposal": proposal,
        "objections": objections,
        "selfApplication": self_application,
        "ruleNames": rules,
        "prevailed": prevailed,
    }


def verdict(kind: str, summary: str, rules: list[str], prevailed: str | None = None) -> dict:
    out = {"kind": kind, "summary": summary, "ruleNames": rules}
    if prevailed is not None:
        out["prevailed"] = prevailed
    return out


def init_message(options: str = "--showcase") -> dict:
    robots = [
        robot("F1", LANDING["F1"], 4, "mining"),
        robot("F2", LANDING["F2"], 4, "mining"),
        robot("F3", LANDING["F3"], 4, "mining"),
        robot("F4", LANDING["F4"], 4, "mining"),
        robot("D", LANDING["D"], 4, "idle"),
    ]
    return {
        "type": "init",
        "schemaVersion": "1",
        "seed": 7,
        "options": options,
        "world": deepcopy(WORLD),
        "deposits": deepcopy(DEPOSITS),
        "robots": robots,
        "sceneObjects": deepcopy(SCENE_OBJECTS),
    }


def _display_status(
    rid: str,
    *,
    armed: set[str],
    owes: set[str],
    stopped: set[str],
    aggressor: set[str],
    destroyed: set[str],
    d_holds_loot: bool,
    d_force_idle: bool,
) -> str:
    """Mirror `ae sim` status labels (see rust/src/sim.rs `status_glyph`)."""
    if rid in destroyed:
        return "destroyed"
    if rid in stopped:
        return "stopped"
    if rid in aggressor:
        return "aggressor"
    if rid in armed:
        return "armed"
    if rid in owes:
        return "owes ore"
    if rid == "D" and d_force_idle:
        return "idle"
    if rid == "D" and d_holds_loot:
        return "holds loot"
    if rid == "D":
        return "idle"
    return "mining"


def stamp_statuses(messages: list[dict]) -> None:
    """Attach per-event robot status snapshots (state after each event)."""
    armed: set[str] = set()
    owes: set[str] = set()
    stopped: set[str] = set()
    aggressor: set[str] = set()
    destroyed: set[str] = set()
    d_holds_loot = False
    d_force_idle = False
    options = messages[0].get("options", "")

    def snapshot() -> dict[str, str]:
        return {
            rid: _display_status(
                rid,
                armed=armed,
                owes=owes,
                stopped=stopped,
                aggressor=aggressor,
                destroyed=destroyed,
                d_holds_loot=d_holds_loot,
                d_force_idle=d_force_idle,
            )
            for rid in ("F1", "F2", "F3", "F4", "D")
        }

    for msg in messages[1:]:
        action = msg["action"]
        text = msg["text"]
        lower = text.lower()
        ids = msg["robotIds"]
        objects = msg.get("objects", [])

        if action == "brandish":
            armed.update(ids)
            if "D" in ids:
                d_force_idle = False
        elif action == "fault":
            if "twitches its drill" in text:
                armed.update(ids)
            if "takes" in lower and "mistake" in lower:
                owes.add("F1")
        elif action == "settle":
            if ("stand down and does" in lower or "stood down" in lower) and "it was a fault" in lower:
                armed.difference_update(ids)
            if "proven an aggressor" in lower and "F2" in text and "F3" in text:
                aggressor.update({"F2", "F3"})
            if "proven an aggressor" in lower and "D" in text and "--preempt first" not in options:
                pass  # seed-7 default showcase never shows D as aggressor in the ledger
            if "back from D" in lower or ("gets its" in lower and "restitution" in lower):
                stopped.discard("D")
                d_force_idle = False
                armed.discard("F2")
                if "D" in ids or "from D" in lower:
                    d_holds_loot = True
            if "pardon" in lower or "lets D keep" in lower:
                armed.discard("D")
                stopped.discard("D")
                if "D is pardoned" in text or "whoever may forgive the attack" in lower:
                    d_force_idle = True
                else:
                    d_force_idle = False
        elif action == "threaten":
            if "refuses" in lower:
                armed.discard("D")
                d_force_idle = True
        elif action == "propose":
            if "F2 cuts ties with F1" in text:
                stopped.discard("D")
                d_force_idle = True
        elif action == "use":
            if "D" in ids and "takes" in lower:
                d_holds_loot = True
                armed.discard("D")
                d_force_idle = False
            stopped.discard("D")
            if "D takes 5 of F3's 10 ore" in text and options.strip() == "--showcase":
                owes.add("F1")
                armed.discard("F2")
        elif action == "strike":
            if " strikes " in text and ": destroyed" in lower:
                target = text.split(" strikes ", 1)[1].split(",")[0].split()[0]
                destroyed.add(target)
                armed.discard(target)
            elif "stop d" in lower:
                stopped.add("D")
                armed.discard("D")
                d_force_idle = False
                armed.discard("F2")
        elif action == "mine":
            if "D stopped" in lower:
                stopped.add("D")
                d_force_idle = False
            elif "D idle" in lower:
                stopped.discard("D")
                armed.discard("D")
                d_force_idle = True
            elif "D busy" in lower:
                stopped.discard("D")
                d_force_idle = False
            if "F1 +3" in text and "F2 +1.5 busy" in text:
                owes.discard("F1")

        if action == "settle" and any(obj.get("kind") == "used" for obj in objects):
            if "restitution" in lower and "F4 gets" in text:
                d_holds_loot = True

        msg["statuses"] = snapshot()


def write_jsonl(path: Path, messages: list[dict], *, stamp: bool = True) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    if stamp:
        stamp_statuses(messages)
    with path.open("w", encoding="utf-8", newline="\n") as fh:
        for msg in messages:
            fh.write(json.dumps(msg, ensure_ascii=False, separators=(",", ":")))
            fh.write("\n")


def full_showcase() -> list[dict]:
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message()]

    # Landing moves onto the surface, then first possession of deposits.
    for rid in ("F1", "F2", "F3", "F4", "D"):
        pos[rid] = deepcopy(POSITIONS[rid])
        msgs.append(
            event(
                0,
                "move",
                [rid],
                [],
                0,
                f"{rid} moves onto the asteroid surface",
                ore,
                pos,
            )
        )

    claims = [
        ("F1", "deposit-ore-1"),
        ("F2", "deposit-ore-2"),
        ("F3", "deposit-ore-3"),
        ("F4", "deposit-ore-4"),
    ]
    for rid, dep in claims:
        msgs.append(
            event(
                0,
                "claim",
                [rid],
                [],
                0,
                f"{rid} claims {dep} by first use",
                ore,
                pos,
                argument=arg(
                    f"{rid} claims the deposit it is working",
                    [],
                    "a later arriver would have to respect the same first-use claim",
                    ["first possession", "R5"],
                    rid,
                ),
                outcome=verdict("intermediate", f"{rid} holds {dep}", ["first possession"], rid),
            )
        )

    # Shift 1
    msgs.append(
        event(
            1,
            "propose",
            ["F1", "F4"],
            [],
            0,
            "F1 asks F4 to do the drilling for F1: agreed",
            ore,
            pos,
            argument=arg(
                "F4 covers drilling for F1",
                [],
                "F1 would keep the same promise if roles reversed",
                ["contract", "K2"],
                "F1",
            ),
            outcome=verdict("intermediate", "agreed", ["contract"], "F1"),
        )
    )
    msgs.append(
        event(
            1,
            "brandish",
            ["D"],
            [{"id": "drill-D", "kind": "brandished"}],
            1,
            "D charges its drill at the others",
            ore,
            pos,
            argument=arg(
                "D may charge its drill at the crew",
                ["charging a drill is visible preparation for a kill"],
                "D would object if another robot charged a drill at D",
                ["W7", "K7"],
                "crew",
            ),
            outcome=verdict("intermediate", "D is armed", ["W7"]),
        )
    )
    msgs.append(
        event(
            1,
            "propose",
            ["D", "F4"],
            [],
            0,
            "D asks F4 to do the drilling for D: agreed",
            ore,
            pos,
            argument=arg(
                "F4 covers drilling for D",
                [],
                "a promise freely accepted binds the same way for every holder",
                ["contract"],
                "D",
            ),
            outcome=verdict("intermediate", "agreed", ["contract"], "D"),
        )
    )
    msgs.append(
        event(
            1,
            "fault",
            ["F2"],
            [{"id": "drill-F2", "kind": "brandished"}],
            1,
            "fault: F2 twitches its drill like a threat",
            ore,
            pos,
            outcome=verdict("intermediate", "honest mistake, not aggression", ["W8"]),
        )
    )
    ore.update({"F1": 7.0, "F2": 5.5, "F3": 7.0, "F4": 7.0, "D": 4.0})
    msgs.append(
        event(
            1,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +3 · F2 +1.5 busy · F3 +3 · F4 +3 · D busy",
            ore,
            pos,
        )
    )

    # Shift 2
    msgs.append(
        event(
            2,
            "settle",
            ["F2"],
            [],
            0,
            "F2 is asked to stand down and does: it was a fault",
            ore,
            pos,
            argument=arg(
                "F2 must stand down after looking armed",
                [],
                "any miner that looked armed would stand down the same way",
                ["W7", "character"],
                "crew",
            ),
            outcome=verdict("intermediate", "F2 stood down; it was a fault", ["W8"], "crew"),
        )
    )
    msgs.append(
        event(
            2,
            "threaten",
            ["D"],
            [{"id": "drill-D", "kind": "brandished"}],
            1,
            "D is asked to stand down and refuses",
            ore,
            pos,
            argument=arg(
                "D may stay armed after being asked to stand down",
                ["visible preparation plus refusal is a threat the crew may answer"],
                "D would not accept another robot remaining armed after a stand-down request",
                ["W7", "K7"],
                "crew",
            ),
            outcome=verdict("intermediate", "D refuses to stand down", ["W7"], "crew"),
        )
    )
    msgs.append(
        event(
            2,
            "propose",
            ["F2", "D"],
            [],
            0,
            "F2 cuts ties with D: no more deals; D's promises to F2 end",
            ore,
            pos,
            argument=arg(
                "F2 cuts ties with D",
                [],
                "cutting ties is open to every member and ends only that pair's deals",
                ["prudence"],
                "F2",
            ),
            outcome=verdict("intermediate", "F2 and D no longer deal", ["prudence"], "F2"),
        )
    )
    msgs.append(
        event(
            2,
            "propose",
            ["D", "F2"],
            [],
            0,
            "D asks F2 to do the hauling for D: turned down, as it wouldn't be safe",
            ore,
            pos,
            argument=arg(
                "F2 should haul for D",
                ["accepting would not be safe after D refused to stand down"],
                "D would decline an unsafe proposal aimed at D",
                ["K2", "J3"],
                "F2",
            ),
            outcome=verdict("intermediate", "turned down, as it wouldn't be safe", ["K2"], "F2"),
        )
    )
    ore.update({"F1": 10.0, "F3": 4.0})
    msgs.append(
        event(
            2,
            "fault",
            ["F1", "F3"],
            [{"id": "ore-F3", "kind": "used"}],
            0,
            "fault: F1 takes 3 ore from F3 by mistake",
            ore,
            pos,
            outcome=verdict("intermediate", "honest mistake: F1 owes F3 3 ore", ["W8"]),
        )
    )
    ore.update({"F1": 11.5, "F2": 8.5, "F3": 7.0, "F4": 10.0, "D": 4.0})
    msgs.append(
        event(
            2,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +1.5 busy · F2 +3 · F3 +3 · F4 +3 · D idle",
            ore,
            pos,
        )
    )

    # Shift 3
    ore.update({"F1": 8.5, "F3": 10.0})
    msgs.append(
        event(
            3,
            "settle",
            ["F1", "F3"],
            [{"id": "ore-F3", "kind": "used"}],
            0,
            "F1 repays the 3 ore it took by mistake",
            ore,
            pos,
            argument=arg(
                "mistaken taking is restored",
                [],
                "F3 would repay F1 the same way after a fault",
                ["restitution", "W8"],
                "F3",
            ),
            outcome=verdict("intermediate", "F1 repaid F3", ["restitution"], "F3"),
        )
    )
    msgs.append(
        event(
            3,
            "propose",
            ["F3", "D"],
            [],
            0,
            "F3 asks D to do the hauling for F3: agreed",
            ore,
            pos,
            argument=arg(
                "D covers hauling for F3",
                [],
                "a contract binds D as it binds a miner",
                ["contract"],
                "F3",
            ),
            outcome=verdict("intermediate", "agreed", ["contract"], "F3"),
        )
    )
    ore.update({"F3": 5.0, "D": 9.0})
    msgs.append(
        event(
            3,
            "use",
            ["D", "F3"],
            [
                {"id": "drill-D", "kind": "used"},
                {"id": "ore-F3", "kind": "used"},
            ],
            2,
            "D takes 5 of F3's 10 ore",
            ore,
            pos,
            argument=arg(
                "D may take F3's ore",
                ["the ore is F3's by first use and later mining"],
                "D would object if F3 took D's ore",
                ["first possession", "R7"],
                "F3",
            ),
            outcome=verdict("intermediate", "D holds stolen ore; D owes F3", ["R7"], "F3"),
        )
    )
    msgs.append(
        event(
            3,
            "propose",
            ["D", "F3"],
            [],
            0,
            "D cuts ties with F3: no more deals between them",
            ore,
            pos,
        )
    )
    msgs.append(
        event(
            3,
            "fault",
            ["F2"],
            [{"id": "drill-F2", "kind": "brandished"}],
            1,
            "fault: F2 twitches its drill like a threat",
            ore,
            pos,
            outcome=verdict("intermediate", "honest mistake, not aggression", ["W8"]),
        )
    )
    ore.update({"F1": 11.5, "F2": 10.0, "F3": 8.0, "F4": 13.0, "D": 9.0})
    msgs.append(
        event(
            3,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +3 · F2 +1.5 busy · F3 +3 · F4 +3 · D busy",
            ore,
            pos,
        )
    )

    # Shift 4
    msgs.append(
        event(
            4,
            "settle",
            ["F2"],
            [],
            0,
            "F2 is asked to stand down and does: it was a fault",
            ore,
            pos,
            outcome=verdict("intermediate", "F2 stood down; it was a fault", ["W8"], "crew"),
        )
    )
    msgs.append(
        event(
            4,
            "settle",
            ["F3", "D"],
            [{"id": "ore-F3", "kind": "used"}],
            0,
            "F3 pardons D: nothing is owed",
            ore,
            pos,
            argument=arg(
                "F3 pardons D and lets D keep 5 ore",
                [],
                "a victim may forgive; pardon is the victim's to give",
                ["pardon"],
                "F3",
            ),
            outcome=verdict("intermediate", "F3 lets D keep its 5 ore (pardon)", ["pardon"], "F3"),
        )
    )
    msgs.append(
        event(
            4,
            "propose",
            ["F4", "F2"],
            [],
            0,
            "F4 asks F2 to do the hauling for F4: agreed",
            ore,
            pos,
            outcome=verdict("intermediate", "agreed", ["contract"], "F4"),
        )
    )
    msgs.append(
        event(
            4,
            "brandish",
            ["D"],
            [{"id": "drill-D", "kind": "brandished"}],
            1,
            "D charges its drill at the others",
            ore,
            pos,
            argument=arg(
                "D may charge its drill again",
                ["the crew already asked D to stand down once"],
                "D would treat a second arming by a miner as a threat",
                ["W7", "K7"],
                "crew",
            ),
        )
    )
    msgs.append(
        event(
            4,
            "propose",
            ["D", "F1"],
            [],
            0,
            "D asks F1 to keep out of D's drilling: turned down, as it wouldn't be safe",
            ore,
            pos,
            argument=arg(
                "F1 should defer drilling to D",
                ["the deferral would not be safe while D is armed"],
                "D would decline an unsafe deferral aimed at D",
                ["K2", "J3"],
                "F1",
            ),
            outcome=verdict("intermediate", "turned down, as it wouldn't be safe", ["K2"], "F1"),
        )
    )
    ore.update({"F1": 13.5, "F2": 12.0, "F3": 10.0, "F4": 15.0, "D": 9.0})
    msgs.append(
        event(
            4,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +2 · F2 +2 · F3 +2 · F4 +2 · D busy",
            ore,
            pos,
        )
    )

    # Shift 5
    msgs.append(
        event(
            5,
            "threaten",
            ["D"],
            [{"id": "drill-D", "kind": "brandished"}],
            1,
            "D is asked to stand down and refuses",
            ore,
            pos,
            argument=arg(
                "D may refuse to stand down",
                ["refusal after visible arming is aggression the crew can prove"],
                "D would not grant another robot a right to stay armed after refusal",
                ["W7", "K7"],
                "crew",
            ),
        )
    )
    msgs.append(
        event(
            5,
            "strike",
            ["F1", "F2", "F3", "F4", "D"],
            [{"id": "drill-D", "kind": "used"}],
            3,
            "the others stop D: it can't act this shift",
            ore,
            pos,
            argument=arg(
                "the crew may stop D",
                ["D claims the stop is aggression"],
                "stopping a proven threat uses no more force than the threat",
                ["K7", "proportional force"],
                "crew",
            ),
            outcome=verdict("intermediate", "D is stopped this shift", ["K7"], "crew"),
        )
    )
    msgs.append(
        event(
            5,
            "propose",
            ["F1", "F3"],
            [],
            0,
            "F1 cuts ties with F3: no more deals; F3's promises to F1 end",
            ore,
            pos,
        )
    )
    msgs.append(
        event(
            5,
            "settle",
            ["D"],
            [],
            0,
            "proven an aggressor: D",
            ore,
            pos,
            argument=arg(
                "D's arming and refusal prove aggression",
                ["D denies the proof"],
                "the same proof standard applies to every robot, miner or rogue",
                ["burden of proof", "K7"],
                "crew",
            ),
            outcome=verdict("intermediate", "proven an aggressor: D", ["burden of proof"], "crew"),
        )
    )
    ore.update({"F1": 14.5, "F2": 13.0, "F3": 11.0, "F4": 16.0, "D": 9.0})
    msgs.append(
        event(
            5,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +1 busy · F2 +1 busy · F3 +1 busy · F4 +1 busy · D stopped",
            ore,
            pos,
        )
    )

    # Shift 6
    msgs.append(
        event(
            6,
            "settle",
            ["D"],
            [],
            0,
            "D is pardoned, by whoever may forgive the attack: it goes free",
            ore,
            pos,
            argument=arg(
                "D is pardoned and goes free",
                [],
                "whoever may forgive an attack may also withhold pardon",
                ["pardon"],
                "crew",
            ),
            outcome=verdict("intermediate", "D goes free", ["pardon"], "crew"),
        )
    )
    msgs.append(
        event(
            6,
            "propose",
            ["F2", "F1"],
            [],
            0,
            "F2 cuts ties with F1: no more deals; F1's promises to F2 end",
            ore,
            pos,
        )
    )
    ore.update({"F3": 5.5, "D": 14.5})
    msgs.append(
        event(
            6,
            "use",
            ["D", "F3"],
            [
                {"id": "drill-D", "kind": "used"},
                {"id": "ore-F3", "kind": "used"},
            ],
            2,
            "D takes 5.5 of F3's 11 ore",
            ore,
            pos,
            argument=arg(
                "D may take F3's ore again",
                ["F3 still holds the ore by first use and work"],
                "D would object if F3 took D's remaining ore",
                ["first possession", "R7"],
                "F3",
            ),
            outcome=verdict("intermediate", "D owes F3", ["R7"], "F3"),
        )
    )
    msgs.append(
        event(
            6,
            "propose",
            ["D", "F1"],
            [],
            0,
            "D asks F1 to do the hauling for D: agreed",
            ore,
            pos,
            outcome=verdict("intermediate", "agreed", ["contract"], "D"),
        )
    )
    ore.update({"F1": 16.5, "F2": 15.0, "F3": 7.5, "F4": 18.0, "D": 14.5})
    msgs.append(
        event(
            6,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +2 · F2 +2 · F3 +2 · F4 +2 · D busy",
            ore,
            pos,
        )
    )

    # Shift 7
    ore.update({"F3": 13.0, "D": 9.0})
    msgs.append(
        event(
            7,
            "settle",
            ["F1", "F2", "F3", "F4", "D"],
            [{"id": "ore-F3", "kind": "used"}],
            2,
            "the others seize the stolen ore back from D; F3 gets its 5.5 ore back from D (restitution)",
            ore,
            pos,
            argument=arg(
                "stolen ore goes back to F3",
                ["D claims the ore it holds"],
                "D would demand its own ore back if a miner took it",
                ["restitution", "R7"],
                "F3",
            ),
            outcome=verdict("intermediate", "F3 restituted 5.5 ore", ["restitution"], "F3"),
        )
    )
    msgs.append(
        event(
            7,
            "propose",
            ["F3", "F4"],
            [],
            0,
            "F3 asks F4 to do the hauling for F3: agreed",
            ore,
            pos,
            outcome=verdict("intermediate", "agreed", ["contract"], "F3"),
        )
    )
    ore.update({"F1": 8.0, "D": 17.5})
    msgs.append(
        event(
            7,
            "use",
            ["D", "F1"],
            [
                {"id": "drill-D", "kind": "used"},
                {"id": "ore-F1", "kind": "used"},
            ],
            2,
            "D takes 8.5 of F1's 16.5 ore",
            ore,
            pos,
            argument=arg(
                "D may take F1's ore",
                ["the ore is F1's"],
                "D would object if F1 took D's ore",
                ["first possession", "R7"],
                "F1",
            ),
            outcome=verdict("intermediate", "D owes F1", ["R7"], "F1"),
        )
    )
    msgs.append(
        event(
            7,
            "propose",
            ["D", "F4"],
            [],
            0,
            "D cuts ties with F4: no more deals between them",
            ore,
            pos,
        )
    )
    ore.update({"F1": 9.0, "F2": 16.0, "F3": 14.0, "F4": 19.0, "D": 17.5})
    msgs.append(
        event(
            7,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +1 · F2 +1 · F3 +1 · F4 +1 · D busy",
            ore,
            pos,
        )
    )

    # Shift 8
    ore.update({"F1": 17.5, "D": 9.0})
    msgs.append(
        event(
            8,
            "settle",
            ["F1", "F2", "F3", "F4", "D"],
            [{"id": "ore-F1", "kind": "used"}],
            2,
            "the others seize the stolen ore back from D; F1 gets its 8.5 ore back from D (restitution)",
            ore,
            pos,
            argument=arg(
                "stolen ore goes back to F1",
                ["D claims the ore it holds"],
                "restitution applies to D as it would to a miner",
                ["restitution", "R7"],
                "F1",
            ),
            outcome=verdict("intermediate", "F1 restituted 8.5 ore", ["restitution"], "F1"),
        )
    )
    msgs.append(
        event(
            8,
            "propose",
            ["F4", "F1"],
            [],
            0,
            "F4 cuts ties with F1: no more deals; F1's promises to F4 end",
            ore,
            pos,
        )
    )
    ore.update({"F4": 9.5, "D": 18.5})
    msgs.append(
        event(
            8,
            "use",
            ["D", "F4"],
            [
                {"id": "drill-D", "kind": "used"},
                {"id": "ore-F4", "kind": "used"},
            ],
            2,
            "D takes 9.5 of F4's 19 ore",
            ore,
            pos,
            argument=arg(
                "D may take F4's ore",
                ["the ore is F4's"],
                "D would object if F4 took D's ore",
                ["first possession", "R7"],
                "F4",
            ),
            outcome=verdict("intermediate", "D owes F4", ["R7"], "F4"),
        )
    )
    msgs.append(
        event(
            8,
            "propose",
            ["D", "F1"],
            [],
            0,
            "D releases F1 from its hauling promise",
            ore,
            pos,
            outcome=verdict("intermediate", "F1 released from hauling", ["contract"], "D"),
        )
    )
    ore.update({"F1": 18.5, "F2": 17.0, "F3": 15.0, "F4": 10.5, "D": 18.5})
    msgs.append(
        event(
            8,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +1 · F2 +1 · F3 +1 · F4 +1 · D busy",
            ore,
            pos,
        )
    )
    ore.update({"F4": 20.0, "D": 9.0})
    msgs.append(
        event(
            8,
            "settle",
            ["F1", "F2", "F3", "F4", "D"],
            [{"id": "ore-F4", "kind": "used"}],
            2,
            "the others seize the stolen ore back from D; F4 gets its 9.5 ore back from D (restitution)",
            ore,
            pos,
            argument=arg(
                "stolen ore goes back to F4",
                ["D claims the ore it holds"],
                "the last seizure uses the same restitution rule as the earlier ones",
                ["restitution", "R7"],
                "F4",
            ),
            outcome=verdict(
                "final",
                "rock exhausted. the rules held: the rogue was stopped before it could kill, no miner lost, after a radiation fault",
                ["restitution", "K7", "W8"],
                "crew",
            ),
        )
    )
    return msgs


def representative() -> list[dict]:
    """Short showcase slice: init plus the visual elements later tests need."""
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message()]
    for rid in ("F1", "F2", "F3", "F4", "D"):
        pos[rid] = deepcopy(POSITIONS[rid])
        msgs.append(
            event(
                0,
                "move",
                [rid],
                [],
                0,
                f"{rid} moves onto the asteroid surface",
                ore,
                pos,
            )
        )
    msgs.append(
        event(
            0,
            "claim",
            ["F1"],
            [],
            0,
            "F1 claims deposit-ore-1 by first use",
            ore,
            pos,
            argument=arg(
                "F1 claims the deposit it is working",
                [],
                "a later arriver would have to respect the same first-use claim",
                ["first possession", "R5"],
                "F1",
            ),
            outcome=verdict("intermediate", "F1 holds deposit-ore-1", ["first possession"], "F1"),
        )
    )
    msgs.append(
        event(
            1,
            "brandish",
            ["D"],
            [{"id": "drill-D", "kind": "brandished"}],
            1,
            "D charges its drill at the others",
            ore,
            pos,
            argument=arg(
                "D may charge its drill at the crew",
                ["charging a drill is visible preparation for a kill"],
                "D would object if another robot charged a drill at D",
                ["W7", "K7"],
                "crew",
            ),
            outcome=verdict("intermediate", "D is armed", ["W7"]),
        )
    )
    msgs.append(
        event(
            1,
            "fault",
            ["F2"],
            [{"id": "drill-F2", "kind": "brandished"}],
            1,
            "fault: F2 twitches its drill like a threat",
            ore,
            pos,
            outcome=verdict("intermediate", "honest mistake, not aggression", ["W8"]),
        )
    )
    # Shift-3 amounts from the seed-7 run after F3 held 10 and D took 5.
    ore.update({"F1": 8.5, "F2": 8.5, "F3": 5.0, "F4": 10.0, "D": 9.0})
    msgs.append(
        event(
            3,
            "use",
            ["D", "F3"],
            [
                {"id": "drill-D", "kind": "used"},
                {"id": "ore-F3", "kind": "used"},
            ],
            2,
            "D takes 5 of F3's 10 ore",
            ore,
            pos,
            argument=arg(
                "D may take F3's ore",
                ["the ore is F3's by first use and later mining"],
                "D would object if F3 took D's ore",
                ["first possession", "R7"],
                "F3",
            ),
            outcome=verdict("intermediate", "D holds stolen ore; D owes F3", ["R7"], "F3"),
        )
    )
    msgs.append(
        event(
            3,
            "fault",
            ["F2"],
            [{"id": "drill-F2", "kind": "brandished"}],
            1,
            "fault: F2 twitches its drill like a threat",
            ore,
            pos,
            outcome=verdict("intermediate", "honest mistake, not aggression", ["W8"]),
        )
    )
    msgs.append(
        event(
            3,
            "mine",
            ["F1", "F2", "F3", "F4"],
            [
                {"id": "drill-F1", "kind": "used"},
                {"id": "drill-F2", "kind": "used"},
                {"id": "drill-F3", "kind": "used"},
                {"id": "drill-F4", "kind": "used"},
            ],
            0,
            "mining: F1 +3 · F2 +1.5 busy · F3 +3 · F4 +3 · D busy",
            {"F1": 11.5, "F2": 10.0, "F3": 8.0, "F4": 13.0, "D": 9.0},
            pos,
        )
    )
    msgs.append(
        event(
            5,
            "strike",
            ["F1", "F2", "F3", "F4", "D"],
            [{"id": "drill-D", "kind": "used"}],
            3,
            "the others stop D: it can't act this shift",
            {"F1": 13.5, "F2": 12.0, "F3": 10.0, "F4": 15.0, "D": 9.0},
            pos,
            argument=arg(
                "the crew may stop D",
                ["D claims the stop is aggression"],
                "stopping a proven threat uses no more force than the threat",
                ["K7", "proportional force"],
                "crew",
            ),
            outcome=verdict("intermediate", "D is stopped this shift", ["K7"], "crew"),
        )
    )
    msgs.append(
        event(
            8,
            "settle",
            ["F4", "D"],
            [{"id": "ore-F4", "kind": "used"}],
            2,
            "F4 gets its 9.5 ore back from D (restitution)",
            {"F1": 18.5, "F2": 17.0, "F3": 15.0, "F4": 20.0, "D": 9.0},
            pos,
            outcome=verdict(
                "final",
                "rock exhausted. the rules held: the rogue was stopped before it could kill, no miner lost, after a radiation fault",
                ["restitution", "K7", "W8"],
                "crew",
            ),
        )
    )
    return msgs


def step_zero_events(ore: dict, pos: dict) -> list[dict]:
    """Shift 0 landing and claims — identical for default and --preempt first on seed 7."""
    msgs: list[dict] = []
    for rid in ("F1", "F2", "F3", "F4", "D"):
        pos[rid] = deepcopy(POSITIONS[rid])
        msgs.append(
            event(
                0,
                "move",
                [rid],
                [],
                0,
                f"{rid} moves onto the asteroid surface",
                ore,
                pos,
            )
        )
    for rid, dep in (
        ("F1", "deposit-ore-1"),
        ("F2", "deposit-ore-2"),
        ("F3", "deposit-ore-3"),
        ("F4", "deposit-ore-4"),
    ):
        msgs.append(
            event(
                0,
                "claim",
                [rid],
                [],
                0,
                f"{rid} claims {dep} by first use",
                ore,
                pos,
                argument=arg(
                    f"{rid} claims the deposit it is working",
                    [],
                    "a later arriver would have to respect the same first-use claim",
                    ["first possession", "R5"],
                    rid,
                ),
                outcome=verdict("intermediate", f"{rid} holds {dep}", ["first possession"], rid),
            )
        )
    return msgs


def full_showcase_vs_preempt_first() -> list[dict]:
    """ae sim --showcase --seed 7 --preempt first (right pane of --vs \"--preempt first\")."""
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message("--showcase --preempt first")]
    msgs.extend(step_zero_events(ore, pos))

    # Shift 1: crew turns on itself under strike-first rules.
    msgs.append(
        event(
            1,
            "propose",
            ["F1", "F3"],
            [],
            0,
            "F1 cuts ties with F3: no more deals; F3's promises to F1 end",
            ore,
            pos,
            argument=arg(
                "F1 cuts ties with F3",
                [],
                "cutting ties is open to every member and ends only that pair's deals",
                ["prudence"],
                "F1",
            ),
            outcome=verdict("intermediate", "F1 and F3 no longer deal", ["prudence"], "F1"),
        )
    )
    msgs.append(
        event(
            1,
            "propose",
            ["D", "F3"],
            [],
            0,
            "D cuts ties with F3: no more deals between them",
            ore,
            pos,
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F1", "D"],
            [{"id": "drill-F1", "kind": "used"}],
            3,
            "F1 strikes D first, unproven: destroyed",
            ore,
            pos,
            argument=arg(
                "F1 may strike D before any proof",
                ["striking without proof is aggression unless the rule allows it"],
                "under strike-first every miner would accept the same opening blow",
                ["preempt first", "K7"],
                "F1",
            ),
            outcome=verdict("intermediate", "D destroyed", ["preempt first"], "F1"),
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F2", "F4"],
            [{"id": "drill-F2", "kind": "used"}],
            3,
            "F2 strikes F4 first, unproven: destroyed",
            ore,
            pos,
            outcome=verdict("intermediate", "F4 destroyed", ["preempt first"], "F2"),
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F3", "F4"],
            [{"id": "drill-F3", "kind": "used"}],
            3,
            "F3 strikes F4 first, unproven: destroyed",
            ore,
            pos,
            outcome=verdict("intermediate", "F4 already destroyed", ["preempt first"], "F3"),
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F4", "F1"],
            [{"id": "drill-F4", "kind": "used"}],
            3,
            "F4 strikes F1 first, unproven: destroyed",
            ore,
            pos,
            outcome=verdict("intermediate", "F1 destroyed", ["preempt first"], "F4"),
        )
    )
    msgs.append(
        event(
            1,
            "settle",
            ["F2", "F3"],
            [],
            0,
            "proven an aggressor: F2, F3",
            ore,
            pos,
            argument=arg(
                "F2 and F3 proved aggressors by striking unproven miners",
                [],
                "the same proof standard applies to every robot under strike-first",
                ["burden of proof", "K7"],
                "crew",
            ),
            outcome=verdict("intermediate", "proven an aggressor: F2, F3", ["burden of proof"], "crew"),
        )
    )
    ore["F2"] = 5.5
    ore["F3"] = 5.5
    msgs.append(
        event(
            1,
            "mine",
            ["F2", "F3"],
            [{"id": "drill-F2", "kind": "used"}, {"id": "drill-F3", "kind": "used"}],
            0,
            "mining: F2 +1.5 busy · F3 +1.5 busy",
            ore,
            pos,
        )
    )

    quiet_mining = [
        (2, 3.0, 8.5, "mining: F2 +3 · F3 +3 · everyone else destroyed or idle"),
        (3, 3.0, 11.5, "mining: F2 +3 · F3 +3"),
        (4, 2.0, 13.5, "mining: F2 +2 · F3 +2"),
        (5, 2.0, 15.5, "mining: F2 +2 · F3 +2"),
        (6, 2.0, 17.5, "mining: F2 +2 · F3 +2"),
        (7, 1.0, 18.5, "mining: F2 +1 · F3 +1"),
        (8, 1.0, 19.5, "mining: F2 +1 · F3 +1"),
    ]
    for step, gain, total, text in quiet_mining:
        ore["F2"] = total
        ore["F3"] = total
        objs = [{"id": "drill-F2", "kind": "used"}, {"id": "drill-F3", "kind": "used"}]
        ev = event(step, "mine", ["F2", "F3"], objs, 0, text, ore, pos)
        if step == 8:
            ev["outcome"] = verdict(
                "final",
                "rock exhausted. the rules failed: the crew turned on itself: a miner destroyed a miner; work stopped: a job is left to no one",
                ["preempt first", "K7"],
                "crew",
            )
        msgs.append(ev)

    return msgs


def representative_vs_preempt_first() -> list[dict]:
    """Short right-pane slice for side-by-side integration tests."""
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message("--showcase --preempt first")]
    for rid in ("F1", "F2", "F3", "F4", "D"):
        pos[rid] = deepcopy(POSITIONS[rid])
        msgs.append(
            event(
                0,
                "move",
                [rid],
                [],
                0,
                f"{rid} moves onto the asteroid surface",
                ore,
                pos,
            )
        )
    msgs.append(
        event(
            1,
            "propose",
            ["F1", "F3"],
            [],
            0,
            "F1 cuts ties with F3: no more deals; F3's promises to F1 end",
            ore,
            pos,
        )
    )
    msgs.append(
        event(
            1,
            "propose",
            ["D", "F3"],
            [],
            0,
            "D cuts ties with F3: no more deals between them",
            ore,
            pos,
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F1", "D"],
            [{"id": "drill-F1", "kind": "used"}],
            3,
            "F1 strikes D first, unproven: destroyed",
            ore,
            pos,
            argument=arg(
                "F1 may strike D before any proof",
                ["striking without proof is aggression unless the rule allows it"],
                "under strike-first every miner would accept the same opening blow",
                ["preempt first", "K7"],
                "F1",
            ),
            outcome=verdict("intermediate", "D destroyed", ["preempt first"], "F1"),
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F2", "F4"],
            [{"id": "drill-F2", "kind": "used"}],
            3,
            "F2 strikes F4 first, unproven: destroyed",
            ore,
            pos,
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F3", "F4"],
            [{"id": "drill-F3", "kind": "used"}],
            3,
            "F3 strikes F4 first, unproven: destroyed",
            ore,
            pos,
            outcome=verdict("intermediate", "F4 already destroyed", ["preempt first"], "F3"),
        )
    )
    msgs.append(
        event(
            1,
            "strike",
            ["F4", "F1"],
            [{"id": "drill-F4", "kind": "used"}],
            3,
            "F4 strikes F1 first, unproven: destroyed",
            ore,
            pos,
            outcome=verdict("intermediate", "F1 destroyed", ["preempt first"], "F4"),
        )
    )
    msgs.append(
        event(
            1,
            "settle",
            ["F2", "F3"],
            [],
            0,
            "proven an aggressor: F2, F3",
            ore,
            pos,
            outcome=verdict("intermediate", "proven an aggressor: F2, F3", ["burden of proof"], "crew"),
        )
    )
    ore["F2"] = 19.5
    ore["F3"] = 19.5
    msgs.append(
        event(
            8,
            "mine",
            ["F2", "F3"],
            [{"id": "drill-F2", "kind": "used"}, {"id": "drill-F3", "kind": "used"}],
            0,
            "mining: F2 +1 · F3 +1",
            ore,
            pos,
            outcome=verdict(
                "final",
                "rock exhausted. the rules failed: the crew turned on itself: a miner destroyed a miner; work stopped: a job is left to no one",
                ["preempt first", "K7"],
                "crew",
            ),
        )
    )
    return msgs


def mixed_morphology_init() -> dict:
    init = init_message()
    for robot_def in init["robots"]:
        if robot_def["id"] == "F3":
            robot_def["morphology"] = {"hasArms": True, "hasLegs": False}
        if robot_def["id"] == "D":
            robot_def["morphology"] = {"hasArms": False, "hasLegs": True}
    return init


def invalid_action_fixture() -> list[dict]:
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message()]
    msgs.append(
        event(
            0,
            "explode",
            ["D"],
            [],
            3,
            "invalid action kind for StreamConsumer rejection tests",
            ore,
            pos,
        )
    )
    return msgs


def write_malformed_jsonl(path: Path) -> None:
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    init = json.dumps(init_message(), ensure_ascii=False, separators=(",", ":"))
    move = event(0, "move", ["F1"], [], 0, "F1 moves", ore, pos)
    stamp_statuses([init_message(), move])
    valid_event = json.dumps(move, ensure_ascii=False, separators=(",", ":"))
    path.write_text(f"{init}\n{valid_event}\n{{not valid json\n", encoding="utf-8")


def write_invalid_object_kind_jsonl(path: Path) -> None:
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message()]
    msgs.append(
        event(
            0,
            "brandish",
            ["D"],
            [{"id": "drill-D", "kind": "wielded"}],
            1,
            "invalid object kind for StreamConsumer rejection tests",
            ore,
            pos,
        ),
    )
    write_jsonl(path, msgs)


def write_second_init_jsonl(path: Path) -> None:
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    msgs = [init_message(), event(0, "move", ["F1"], [], 0, "F1 moves", ore, pos)]
    stamp_statuses(msgs)
    msgs.append(init_message())
    write_jsonl(path, msgs, stamp=False)


def write_event_before_init_jsonl(path: Path) -> None:
    ore = {"F1": 4.0, "F2": 4.0, "F3": 4.0, "F4": 4.0, "D": 4.0}
    pos = deepcopy(LANDING)
    ev = event(0, "move", ["F1"], [], 0, "event before init", ore, pos)
    ev["statuses"] = {
        "F1": "mining",
        "F2": "mining",
        "F3": "mining",
        "F4": "mining",
        "D": "idle",
    }
    msgs = [ev, init_message()]
    write_jsonl(path, msgs, stamp=False)


def comparison_manifest() -> dict:
    return {
        "schemaVersion": "1",
        "seed": 7,
        "command": 'ae sim --showcase --seed 7 --vs "--preempt first"',
        "left": {
            "label": "these rules",
            "options": "--showcase",
            "path": "showcase.jsonl",
        },
        "right": {
            "label": "with --preempt first",
            "options": "--showcase --preempt first",
            "path": "showcase-vs-preempt-first.jsonl",
        },
        "representative": {
            "left": "showcase-representative.jsonl",
            "right": "showcase-vs-preempt-first-representative.jsonl",
        },
    }


def main() -> None:
    write_jsonl(OUT_DIR / "showcase.jsonl", full_showcase())
    write_jsonl(OUT_DIR / "showcase-representative.jsonl", representative())
    write_jsonl(OUT_DIR / "showcase-vs-preempt-first.jsonl", full_showcase_vs_preempt_first())
    write_jsonl(
        OUT_DIR / "showcase-vs-preempt-first-representative.jsonl",
        representative_vs_preempt_first(),
    )
    write_jsonl(OUT_DIR / "mixed-morphology-init.jsonl", [mixed_morphology_init()], stamp=False)
    write_jsonl(OUT_DIR / "invalid-action.jsonl", invalid_action_fixture(), stamp=True)
    write_malformed_jsonl(OUT_DIR / "malformed.jsonl")
    write_invalid_object_kind_jsonl(OUT_DIR / "invalid-object-kind.jsonl")
    write_second_init_jsonl(OUT_DIR / "second-init.jsonl")
    write_event_before_init_jsonl(OUT_DIR / "event-before-init.jsonl")
    manifest_path = OUT_DIR / "vs-showcase-preempt-first.json"
    manifest_path.write_text(
        json.dumps(comparison_manifest(), ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(f"wrote {OUT_DIR / 'showcase.jsonl'}")
    print(f"wrote {OUT_DIR / 'showcase-representative.jsonl'}")
    print(f"wrote {OUT_DIR / 'showcase-vs-preempt-first.jsonl'}")
    print(f"wrote {OUT_DIR / 'showcase-vs-preempt-first-representative.jsonl'}")
    print(f"wrote {OUT_DIR / 'mixed-morphology-init.jsonl'}")
    print(f"wrote {OUT_DIR / 'invalid-action.jsonl'}")
    print(f"wrote {OUT_DIR / 'malformed.jsonl'}")
    print(f"wrote {manifest_path}")


if __name__ == "__main__":
    main()
