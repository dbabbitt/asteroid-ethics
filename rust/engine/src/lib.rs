//! Exhaustive enumeration of a coordination kernel aligned with argumentation ethics (../../docs/kernel.md). It knows nothing of the
//! justification model (`ae-justify`), which decides what is just; here is what follows for a community that lives by it.
//!
//! In dependency order:
//! - `params`: the settings of a scenario family (`Params`): the world, and the rules that can be off.
//! - `grammar`: the meta-proposals a dysfunctional unit may make.
//! - `ctx`: `Ctx` = params + derived geometry; norms and every check on them (safety, prudence).
//! - `state`: `State`, moves, labels.
//! - `engine`: one round.
//! - `drones`: robots that can't argue yet, and the owners that robots act for; all their settings, and what follows from them.
//! - `burdens`: hazards passed to another, and what follows from them.
//! - `outcome`: typed conclusions (`Outcome`) and their wording.
//! - `justice`: the properties every step must have.
//! - `search`: exact counting, closure over all horizons, traces, report text.
//! - `report`: kernel reports and the golden files that pin them.
//! - `experiments`: studies built on the engine; `deviation` and `sample` are two of them.
//! - `evidence`, `dominance`, `custody`, `mixed`: separate small models.
//! - `table`: rows of (parameters, outcome, count) for analysis across parameters.
pub mod params;
pub mod grammar;
pub mod ctx;
pub mod state;
pub mod engine;
pub mod burdens;
pub mod drones;
pub mod outcome;
pub mod justice;
pub mod search;
pub mod report;
pub mod experiments;
pub mod deviation;
pub mod sample;
pub mod evidence;
pub mod dominance;
pub mod custody;
pub mod mixed;
pub mod table;
