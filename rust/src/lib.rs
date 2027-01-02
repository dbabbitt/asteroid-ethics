//! The command `ae` and what is only for showing. The two models are packages of their own, and neither uses the other:
//! - `ae-justify` (justify/): which norms can be justified (../docs/justification.md);
//! - `ae-engine` (engine/): what a community that lives by them can come to (../docs/kernel.md).
//!
//! Here: `sim` (`ae sim`, one run animated) and `colony`, `colony_law`, `colony_mind`, `colony_play` (`ae colony`, a small world to
//! explore: what happens in it, what the ledger says of it, its characters, and logs, replays and the screen).
pub use ae_engine::*;
pub use ae_justify::justify;

pub mod colony;
pub mod colony_law;
pub mod colony_mind;
pub mod colony_play;
pub mod records;
pub mod sim;
pub mod showcase_stream;
pub mod stream;
