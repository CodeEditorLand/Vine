//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Limit::Queue: queue capacity
//!
//! ## Contract
//!
//! - `Const`: `1024` pending appends; the bounded capacity of the coalescing
//!   mpsc queue.
//!
//! ## Limits
//!
//! - A view of `Support::Queue::Const`; the shared capacity owns the value.

/// Maximum pending appends in the bounded coalescing queue.
pub(crate) const Const: usize =
	crate::Server::Notification::Actions::Support::Queue::Const;
