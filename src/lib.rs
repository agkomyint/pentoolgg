//! Pentool: headless command-line layer on top of [`pentool_core`].
//! Every core module is re-exported here under its original
//! path, so `pentool::scene`, `pentool::render` and the rest keep working for the
//! binary, the integration tests and fuzz targets.
//! See `docs/architecture.md`.

pub use pentool_core::*;

/// The agent skill guide, embedded from `skills/pentool-cli/SKILL.md` so any
/// holder of the binary can bootstrap an AI assistant with `pentool skill`.
pub fn agent_skill() -> &'static str {
    include_str!("../skills/pentool-cli/SKILL.md")
}
