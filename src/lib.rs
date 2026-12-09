//! Library target so the domain is `pub` while `main.rs` does not use it yet:
//! unused items in a binary-only crate would fail the dead-code gate.
pub mod domain;
pub mod persistence;
pub mod time;
