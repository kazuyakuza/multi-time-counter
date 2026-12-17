//! Library target exposing `app`, `domain`, `persistence` and `time`; the binary
//! uses `tempusdeck::app`, so public items unused by `main.rs` stay gate-clean.
pub mod app;
pub mod domain;
pub mod persistence;
pub mod settings;
pub mod time;
