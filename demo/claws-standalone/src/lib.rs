//! Thin wrapper so the real Privacy Claws source compiles on its own.
#[path = "../../../crates/omnineko-core/src/error.rs"]
pub mod error;
#[path = "../../../crates/omnineko-core/src/claws.rs"]
pub mod claws;
