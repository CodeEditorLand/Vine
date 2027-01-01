//! # Client::Connection::ConnectToSideCar::ConnectBudget: connect wall-clock budget
//!
//! ## Contract
//!
//! - `Const: Duration`: the total wall-clock budget for one connect, including
//!   every retry; a view of `Policy::Transport::ConnectBudget::Const`.
//!
//! ## Limits
//!
//! - A budget, not a guarantee that a reconnect succeeds.

/// The total wall-clock budget for one connect, including every retry.
pub(super) const Const: Duration =
	crate::Policy::Transport::ConnectBudget::Const;

use std::time::Duration;
