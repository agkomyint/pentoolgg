//! Pentool: headless command-line layer on top of [`pentool_core`].
//! Every core module is re-exported here under its original
//! path, so `pentool::scene`, `pentool::render` and the rest keep working for the
//! binary, the integration tests and fuzz targets.
//! See `docs/architecture.md`.

pub use pentool_core::*;

#[cfg(not(target_arch = "wasm32"))]
pub mod extension;
