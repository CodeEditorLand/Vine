//! # OutputChannelCoalesce::Limit: the forced-flush ceiling
//!
//! ## What this is
//!
//! The maximum buffered bytes per channel before a flush is forced.
//!
//! ## Why it exists
//!
//! Caps memory for any channel emitting unbounded text - a build extension
//! piping `cargo build` stdout - before the timer would fire.
//!
//! ## What it refuses
//!
//! - An unbounded buffer: reaching the ceiling flushes immediately.

pub(crate) const Const:usize = 64 * 1024;
