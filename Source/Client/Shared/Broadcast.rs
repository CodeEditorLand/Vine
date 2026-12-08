//! # Shared::Broadcast: the notification fan-out capacity
//!
//! ## What this is
//!
//! How many notification frames the broadcast channel holds before it drops the
//! oldest.
//!
//! ## Why it exists
//!
//! 4096 covers the worst-case storms - `sky://diagnostics/changed` at 50-200/s
//! during a rust-analyzer cargo check - with margin.
//!
//! ## What it refuses
//!
//! - A silent stall: a subscriber that falls behind loses the oldest frames and
//!   `ReportNotificationLag` makes the loss visible.

pub const Const:usize = 4096;
