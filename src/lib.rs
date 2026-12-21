pub mod audio;
pub mod cli;
pub mod menu;
pub mod persistence;
pub mod session;

// Keep the established hioh::patterns and hioh::rendering paths available to
// native callers while making the platform-neutral implementation reusable by
// other hosts.
pub use hioh_core as core;
pub use hioh_core::{Cycle, Pattern, Phase, PhaseKind};
pub use hioh_core::{patterns, rendering};
