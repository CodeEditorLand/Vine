//! # Vine::Server::Notification::Progress::ProgressReport::Window: the report window
//!
//! ## Contract
//!
//! - `Const`: the window one report may wait for company, 16 ms.
//!
//! ## Limits
//!
//! - A delay bound, not a hard real-time guarantee.

use std::time::Duration;

/// The window one report may wait for company.
pub(super) const Const:Duration = Duration::from_millis(16);
