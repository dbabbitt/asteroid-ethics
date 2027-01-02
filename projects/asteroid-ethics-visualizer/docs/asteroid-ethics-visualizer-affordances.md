# asteroid-ethics-visualizer — robot affordances

Companion to [asteroid-ethics-visualizer-spec.md](asteroid-ethics-visualizer-spec.md), [asteroid-ethics-visualizer-plan.md](asteroid-ethics-visualizer-plan.md), [asteroid-ethics-visualizer-inventory.md](asteroid-ethics-visualizer-inventory.md), and [asteroid-ethics-visualizer-tasks.md](asteroid-ethics-visualizer-tasks.md).

This note records what each robot kind needs in order to perform the actions listed in the Asteroid Ethics repo, and the closed catalogs the visualizer must show. Each catalog entry has its own distinct representation: a manipulator pose, other iconography, or a movement sequence.

## 1. Method

The kernel engine, `ae sim`, and `ae colony` treat robots as abstract agents. Colony gates acts on kind (`Robot`, `Drone`, `Good`), nearness, held or gagged state, goods, and charge. The kernel gates on functional miner versus rogue, alive, drone age, and proof. Arms and legs appear in the visualizer morphology flags and in the tour’s drills. Neither engine refuses an act because a limb flag is false.

Affordances below are the physical and communicative kit a body would need to carry out each listed act in the fiction of the repo. Sources: `rust/engine/src/state.rs`, `rust/src/sim.rs`, `rust/src/colony.rs`, `rust/src/colony_law.rs`, `rust/src/colony_mind.rs`, `docs/kernel.md`, `docs/tour.md`, and visualizer `ACTION_KINDS`.

Counts used by the spec:

| Catalog | Count |
|---------|------:|
| Robot kinds | 6 |
| Affordance types | 12 |
| Visualizer action kinds | 10 |
| Colony unit acts | 40 |
| Catalog representations | 68 |

Colony `Act` also has three world acts (`Wears`, `Revives`, `Lands`). Those are done by the world. They are recorded here. A movement sequence covers `Lands` and many other acts that play out as motion on the asteroid.

## 2. Robot kinds

Each kind has its own representation. Showcase miners F1–F4 share the `sim-f` kind. The two corporations are labels.

| Kind id | Catalog id | World | Role |
|---------|-----------------|-------|------|
| `sim-f` | `kind-sim-f` | `ae sim` / kernel | Functional miner: argues, keeps contracts, mines, uses force on proof or in defence |
| `sim-d` | `kind-sim-d` | `ae sim` / kernel | Rogue: answers proposals, takes, kills, arms, imposes |
| `sim-drone` | `kind-sim-drone` | kernel drones | Last F until upgrade: operated, destroyed, commissioned, or sold; no act or defence until upgrade |
| `colony-robot` | `kind-colony-robot` | `ae colony` | Full colony agent of any temper |
| `colony-drone` | `kind-colony-drone` | `ae colony` | Physical colony agent whose word makes no gift, sale, claim, will, join, build, or letting-go |
| `colony-good` | `kind-colony-good` | `ae colony` | Cargo: taken up, owned, scrapped, or woken; performs no unit act |

Colony tempers share one chassis. Sound: Settler, Trader, Guard, Carer, Talker. Ill: Thief, Brute, Schemer, Tyrant. Wear can turn a sound robot ill. Temper changes the mind, not the kind.

## 3. Affordance types

Each affordance type has its own representation.

| Affordance id | Catalog id | What it covers |
|---------------|-----------------|----------------|
| `locomotion` | `affordance-locomotion` | Legs or drive: colony `Goes`; visualizer `move` |
| `manipulation` | `affordance-manipulation` | Arms: take, give, gather, hold, gag, brandish, scrap |
| `mining-work-tools` | `affordance-mining-work-tools` | Drill and job tools: drilling, hauling, repairs, surveying, sorting, cooling, guard duty; colony `Uses` |
| `cargo-hold` | `affordance-cargo-hold` | Ore, cells, loot, stake |
| `power` | `affordance-power` | Colony cells and charge; charge drains each tick |
| `force` | `affordance-force` | Strike, kill, defend, restrain, collect |
| `visible-arming` | `affordance-visible-arming` | Arm, aim, brandish, stand down, disarm |
| `sight` | `affordance-sight` | Colony sight 7; kernel proof from what was seen |
| `speech-argument` | `affordance-speech-argument` | Propose, accept, refuse, accuse, speak, queue, confess |
| `repair` | `affordance-repair` | Colony `Repairs`; sim job `repairs` |
| `construction` | `affordance-construction` | Colony `Builds` a drone for 6 ore; kernel `--commission` |
| `operator-guardian-link` | `affordance-operator-guardian-link` | Operate a sim drone; colony adopt, hand, abandon, send |

### 3.1 Matrix

`Required` means that kind cannot perform its listed acts without the kit. `Shown` means the visualizer or tour depicts it while the engine leaves it abstract. `Unused` means that kind never uses it.

| Affordance | sim-f | sim-d | sim-drone | colony-robot | colony-drone | colony-good |
|------------|-------|-------|-----------|--------------|--------------|-------------|
| Locomotion | Shown | Shown | Shown | Required | Required | Unused |
| Manipulation | Required | Required | Unused | Required | Required | Unused |
| Mining / work tools | Required | Unused | Unused | Required | Required | Unused |
| Cargo hold | Required | Required | Unused | Required | Required | Unused |
| Power | Unused | Unused | Unused | Required | Required | Unused |
| Force | Required | Required | Unused | Required | Required | Unused |
| Visible arming | Required | Required | Unused | Required | Required | Unused |
| Sight | Required | Required | Unused | Required | Required | Unused |
| Speech / argument | Required | Required | Unused | Required | Shown | Unused |
| Repair | Required | Unused | Unused | Required | Required | Unused |
| Construction | Unused | Unused | Unused | Required | Unused | Unused |
| Operator / guardian link | Required | Unused | Required | Required | Required | Unused |

Default sim rogues dig nothing. `--rogues-mine` adds mining tools to `sim-d`. A sim drone uses the miner kit after upgrade.

## 4. Kit by robot kind

### 4.1 `sim-f`

Mining tools for the shift yield, plus job tools for the six contract classes and guard duty. Cargo for the landing stake and later ore. Speech to propose a norm, waive, cut ties, admit a newcomer, and confess a slip. Force to stop a proven aggressor, hold a killer, and strike in defence; compromised miners can also strike. Visible arming when `--prepared` is on, and a way to stand down or give up the means to kill. Sight and proof. An operator channel when the last F is still a drone.

A slip can make an honest miner take ore, break a promise, or look armed. Those still need manipulation and a visible pose. The kernel never stores x/y. Locomotion appears in the visualizer.

### 4.2 `sim-d`

Manipulation and cargo to take half a victim’s ore and hold loot. Force for Kill and Miss. Visible arming for Arm. A way to Impose a burden, which silences a miner’s next proposal. Speech to accept, break, or refuse a norm, and to propose grammar, waiver, cut, norm, accusation, or a disguised item. Sight of victims and of whether a threat was asked to stand down.

A late rogue lands and, with `--admission`, asks to join the crew. Visualizer fixtures give D a drill that can be brandished or used. The kernel models the strike.

### 4.3 `sim-drone`

A body that can be destroyed, delivered, or sold. An operator link: another F must operate it every round before upgrade. After upgrade, the full miner kit. A drone that never upgrades never joins defence and never argues. With `--commission`, some miner also needs construction.

### 4.4 `colony-robot`

Locomotion at speed 8 onto floor, vein, plot, and the open room. Manipulation to gather piles, hand goods, hold, gag, repair, scrap, and take up a good. Work tools to use a vein or plot; first use claims the tile. Cargo for ore and cells, and a charge store. Force for strike, aim, hold, and collect; a visible aim and a public disarm. Sight 7. Binding speech for gift, sale, letting go, will, join, build, hire, accuse, queue, and forum speech. Repair tools and ore. Construction of a drone for 6 ore. A guardian role: adopt, hand, abandon, send, and feed a ward.

A held robot may still eat, answer, give back, give up its means, let go, speak, repair, accuse, cut, and will. Other acts need free hands. A gagged robot cannot speak, accuse, ask, queue, or will.

### 4.5 `colony-drone`

The same physical kit as a colony robot. A guardian link for care, repair leave, and being sent to take. A voice that others can gag. First use by a drone is logged for review. A drone cannot agree to a sale. Hire and pardon require a robot. When mind falls below faculty, a unit becomes a drone; at 0 it is gone and may become a good.

### 4.6 `colony-good`

No action affordances. Other robots need manipulation to take it up or scrap it. A killer may not take up what is left of the one it ended.

## 5. Visualizer action kinds

Each action kind has its own representation. These ten names are the closed `ActionKind` union.

| Action kind | Catalog id | Maps to | Affordances to show |
|-------------|-----------------|---------|---------------------|
| `mine` | `action-mine` | Sim shift mining | Mining tools; used drill |
| `claim` | `action-claim` | Sim contract or colony first use | Speech, or work tools on a tile |
| `threaten` | `action-threaten` | Arm / aim / refuse to stand down | Visible arming |
| `propose` | `action-propose` | `FAct` or `DProp` | Speech / argument |
| `strike` | `action-strike` | Kill, Miss, or colony `Strikes` | Force |
| `settle` | `action-settle` | Restitution, pardon, repay | Cargo, speech |
| `fault` | `action-fault` | Slip take / breach / arm | Manipulation or visible arming, then speech to confess |
| `brandish` | `action-brandish` | Drill held as a threat | Manipulation, visible arming |
| `use` | `action-use` | Drill or ore put to work | Manipulation, mining tools |
| `move` | `action-move` | Visualizer position change; colony `Goes` | Locomotion |

## 6. Sim and kernel actions

| Action | Who performs it | Affordances |
|--------|-----------------|-------------|
| Mine (shift yield) | F; D only with `--rogues-mine` | Mining tools, cargo |
| Do a contract job | F bound by a cover | Job tools |
| Propose / waive / cut / admit | F proposer | Speech / argument |
| Accept / break / refuse | D | Speech / argument |
| Propose grammar, waive, cut, norm, accuse, disguise | D | Speech / argument |
| Take | D; F on a slip | Manipulation, cargo |
| Kill / Miss | D; compromised F | Force |
| Arm / stand down / disarm | F or D when `--prepared` | Visible arming |
| Impose a burden | D when `--burdens` | Manipulation or a silencing channel |
| Stop, hold, disable | F with proof | Force, sight / proof |
| Settle, pardon, restitute | Debtor, victim, heir | Cargo, speech |
| Confess a slip | Honest F | Speech |
| Land / ask admission | Late D | Locomotion (shown), speech |
| Operate / commission a drone | F operator | Operator link; construction if commissioned |

Kernel `FAct`: Nothing, Norm, Waive, Cut, Admit. Kernel `Resp`: None, Accept, Break, Refuse. Kernel `DProp`: None, Grammar, Waive, Cut, Norm, Accuse, Disguised. Kernel `Strike`: None, Kill, Miss, Take, Arm, Impose. Kernel `Slip`: None, Take, Breach, Arm.

## 7. Colony unit acts

Each of the 40 unit acts has its own representation. Names follow `Act` in `rust/src/colony.rs`.

| Colony act | Catalog id | Who can perform it | Affordances |
|------------|-----------------|--------------------|-------------|
| `Goes` | `colony-goes` | Robot, drone | Locomotion |
| `Uses` | `colony-uses` | Robot, drone | Locomotion, work tools, cargo |
| `Marks` | `colony-marks` | Robot, drone | Presence; a mark is a word and gives nothing |
| `Leaves` | `colony-leaves` | Robot (word) | Speech |
| `Gathers` | `colony-gathers` | Robot, drone | Manipulation, cargo |
| `Eats` | `colony-eats` | Robot, drone | Power, cargo |
| `Gives` | `colony-gives` | Robot (word) | Speech, manipulation, cargo |
| `Sells` | `colony-sells` | Robot (word) | Speech, manipulation, cargo |
| `Takes` | `colony-takes` | Robot, drone | Manipulation, cargo, nearness |
| `Demands` | `colony-demands` | Robot, drone | Force or threat, cargo, nearness |
| `Strikes` | `colony-strikes` | Robot, drone | Force, nearness |
| `Aims` | `colony-aims` | Robot, drone | Visible arming, sight |
| `Asks` | `colony-asks` | Robot, drone | Speech, sight |
| `StandsDown` | `colony-stands-down` | Robot, drone | Visible arming |
| `Refuses` | `colony-refuses` | Robot, drone | Speech, visible arming |
| `Disarms` | `colony-disarms` | Robot, drone | Visible arming |
| `Holds` | `colony-holds` | Robot, drone | Force, manipulation |
| `Releases` | `colony-releases` | Holder | Manipulation |
| `Gags` | `colony-gags` | Robot, drone | Manipulation; target needs a voice |
| `Frees` | `colony-frees` | Robot, drone | Manipulation, nearness |
| `Accuses` | `colony-accuses` | Robot, drone | Speech |
| `Cuts` | `colony-cuts` | Robot, drone | Speech |
| `Queues` | `colony-queues` | Robot in the open room | Speech, locomotion |
| `Speaks` | `colony-speaks` | Robot in the open room, on its turn | Speech / argument |
| `Repays` | `colony-repays` | Debtor | Cargo |
| `Pardons` | `colony-pardons` | Victim robot | Speech |
| `Collects` | `colony-collects` | Robot, drone that saw the wrong | Manipulation, cargo, sight |
| `Adopts` | `colony-adopts` | Robot (word) | Speech, operator / guardian link |
| `Hands` | `colony-hands` | Guardian | Operator / guardian link |
| `Abandons` | `colony-abandons` | Guardian | Operator / guardian link |
| `Repairs` | `colony-repairs` | Robot, drone | Repair, ore, nearness |
| `Harms` | `colony-harms` | Robot, drone | Force; target is a drone |
| `Sends` | `colony-sends` | Guardian | Operator link; drone manipulation |
| `Builds` | `colony-builds` | Robot (word) | Construction, 6 ore, speech |
| `TakesUp` | `colony-takes-up` | Robot, drone | Manipulation |
| `Scraps` | `colony-scraps` | Owner of a good | Manipulation, cargo |
| `Wills` | `colony-wills` | Robot (word) | Speech |
| `Hires` | `colony-hires` | Robot (word) | Speech, cargo |
| `Joins` | `colony-joins` | Robot (word) | Speech, cargo |
| `Quits` | `colony-quits` | Member | Speech, cargo |

World acts, recorded beside the unit-act catalog: `Wears`, `Revives`, `Lands`. `Lands` is a movement sequence. `Wears` and `Revives` are world-driven body changes.

## 8. Colony tempers

| Temper | Kind | Typical acts | Kit those acts lean on |
|--------|------|--------------|------------------------|
| Settler | sound | Uses and leaves places; builds when ore is high | Work tools, construction |
| Trader | sound | Sells cells; takes up and scraps goods | Speech for sale, manipulation |
| Guard | sound | Stays near a hired client | Locomotion, force if defence is needed |
| Carer | sound | Gives cells, repairs, adopts, builds | Cargo, repair, guardian link |
| Talker | sound | Speaks a thesis in the open room; may pardon | Forum speech |
| Thief | ill | Takes goods; works another’s place | Manipulation, work tools |
| Brute | ill | Aims, then strikes unless disarmed | Visible arming, force |
| Schemer | ill | Accuses, demands, marks, adopts | Speech, sight of unguarded drones |
| Tyrant | ill | Gags, holds, repairs, adopts | Manipulation, force |

A robot that must be able to do every colony unit act needs the full `colony-robot` kit, whichever temper it currently wears.

## 9. Union kit

A body that can do every listed act is a mobile miner with arms, a drill or other work tool, cargo for ore and cells, a charge store, a weapon or the same drill used as force, a visible armed pose and a public disarm, sight of nearby acts, a speech channel that others can hear and gag, repair tools, the ability to build and operate a drone, and a forum presence in the open room.

Sim miners already need mining, contracts, argument, and defensive force. Colony robots add place, hunger, guardianship, and the forum. Drones keep the physical kit and lose binding speech. Goods keep none of it.

Inquiry’s propose, object, answer, and mend steps need a reasoner and a listener. They sit outside the robot body list.

## 10. Catalog representation

The visualizer shall show each catalog entry with its own distinct representation. A representation is one of:

| Representation | Use |
|----------------|-----|
| `manipulator` | Arm or tool pose on the acting robot: brandish, use, take, give, hold, gag, repair, scrap |
| `icon` | Other iconography: kind badges, speech, sight, cargo, power, claims, proposals, guardian links |
| `movement` | A sequence of movements on the free-2D surface: go, land, haul, gather, mine, strike approach |

Catalog size: 6 + 12 + 10 + 40 = 68. Catalog entries stay distinct from deposits, land, and the existing brandished/used `drill-*` and `ore-*` objects. A manipulator pose or movement sequence may play on the acting robot rather than as a separate prop.

Init carries the full catalog on every run, including showcase runs that have no colony units, so a viewer can see every kind, affordance, action kind, and colony unit act. Events highlight the catalog entries that the current step uses: the acting robot’s kind, the action kind, any colony unit act, and the affordances that act requires.

### 10.1 Default representation by catalog group

| Group | Default representation | Notes |
|-------|------------------------|-------|
| Robot kinds | `icon` | Kind badge or chassis silhouette on the robot |
| Locomotion, `move`, `Goes`, `Lands` | `movement` | Position change over the step |
| Manipulation, `brandish`, `use`, take/give/hold/gag/repair | `manipulator` | Arm pose; drill may be brandished or used |
| Mining / work tools, `mine`, `Uses`, `Gathers` | `movement` plus `manipulator` | Approach the tile or deposit, then work it |
| Cargo, power, sight, speech, construction, operator link | `icon` | Holdings, charge, forum, and guardian marks |
| Force, `strike`, `Aims`, visible arming | `manipulator` | Armed pose, then the blow or stand-down |
| `claim`, `propose`, `settle`, `fault` | `icon` | Argument and ledger marks; `fault` may add a twitch movement |
| Colony speech acts (`Marks`, `Leaves`, `Accuses`, `Cuts`, `Queues`, `Speaks`, `Wills`, `Joins`, `Quits`, `Pardons`) | `icon` | Word acts |
| Colony transfer and care acts (`Gives`, `Sells`, `Takes`, `Collects`, `Repays`, `Adopts`, `Hands`, `Sends`, `TakesUp`, `Scraps`, `Hires`) | `manipulator` | Goods or a ward change hands |
| `Eats` | `icon` | Cell consumed; charge rises |
| `Builds` | `manipulator` | Drone assembled at a tile |
| `Wears`, `Revives` | `movement` | World-driven body change on the unit |

Stable ids are the catalog ids in sections 2, 3, 5, and 7. Unknown catalog ids are illegal. Unknown representation kinds are illegal.

## 11. References

- `rust/engine/src/state.rs` — `FAct`, `Resp`, `DProp`, `Strike`, `Slip`
- `rust/src/sim.rs` — jobs, mining, rogue display, slips
- `rust/src/colony.rs` — `Act`, `World::act`, `unit_act`, tick charge
- `rust/src/colony_law.rs` — `Kind`
- `rust/src/colony_mind.rs` — temper plans
- `docs/kernel.md` — rounds, drones, prepared arming
- `projects/asteroid-ethics-visualizer/src/types.ts` — `ACTION_KINDS`
