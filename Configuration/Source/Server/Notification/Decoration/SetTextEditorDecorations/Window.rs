//! # Vine::Server::Notification::Decoration::SetTextEditorDecorations::Window: the batch window
//!
//! ## Contract
//!
//! - `Const`: the window one call may wait for company, 16 ms.
//!
//! ## Limits
//!
//! - A delay bound, not a hard real-time guarantee.

use std::time::Duration;

/// The window one call may wait for company.
pub(super) const Const:Duration = Duration::from_millis(16);
