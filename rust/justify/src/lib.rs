//! The justification model of argumentation ethics (../../docs/justification.md): which norms survive the presuppositions of
//! argumentation. It uses nothing of the engine (`ae-engine`): whether a community that lives by a norm survives is no reason for it.
//!
//! - `justify`: two robots, both bodies and one good; the standards, the self-application test, the closed form, and `ae justify`.
//! - the modules it calls: one question each (`force`, `parties`, `necessity`, ...).
//! - `second`: the results of docs/premises.md computed a second way; `wrongs`: the combined model.
pub mod justify;
pub mod characterise;
pub mod openness;
pub mod force;
pub mod necessity;
pub mod parties;
pub mod restitution;
pub mod priority;
pub mod strangers;
pub mod consequences;
pub mod burdens;
pub mod cotenancy;
pub mod reach;
pub mod duties;
pub mod surplus;
pub mod together;
pub mod wrongs;
pub mod second;
