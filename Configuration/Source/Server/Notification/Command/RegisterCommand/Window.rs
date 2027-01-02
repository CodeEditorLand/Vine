//! # Vine::Server::Notification::Actions::Command::RegisterCommand::Window: the batch window
//!
//! ## Contract
//!
//! - `Const`: the window one registration may wait for company, 16 ms.
//!
//! ## Limits
//!
//! - A delay bound, not a hard real-time guarantee.

/// The window one registration may wait for company.
pub(super) const Const: Duration = Duration::from_millis(16);

use std::time::Duration;
