//! # OutputChannelCoalesce::Window: the flush delay
//!
//! ## What this is
//!
//! The maximum delay between an append arriving and its flush to the renderer.
//!
//! ## Why it exists
//!
//! Tuned against the FSEvents / Git-extension 16 ms tick: one frame is enough
//! for a `git status` burst to accumulate without a human-perceptible scroll
//! lag.
//!
//! ## What it refuses
//!
//! - A longer window: anything past a frame reads as lag.

use std::time::Duration;

pub(crate) const Const:Duration = Duration::from_millis(50);
