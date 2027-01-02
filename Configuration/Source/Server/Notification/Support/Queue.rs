//! # Vine::Server::Notification::Actions::Support::Queue: the bounded notification capacity
//!
//! ## Contract
//!
//! - `Const`: `1024`; the bounded mpsc capacity every notification coalescer
//!   uses (`OutputChannelCoalesce`, `ProgressReport`,
//!   `DecorationTypeLifecycle`, `RegisterCommand`, `SetTextEditorDecorations`).
//!
//! ## Limits
//!
//! - Counts queued items, not bytes; each coalescer also bounds its batch bytes
//!   (`Server::Notification::UI::Output::OutputChannelCoalesce::Limit::Const::Const`, `Batch::Policy::BatchPolicyRow`).
//! - A full queue never blocks a handler: callers fall back to an inline emit
//!   or a logged drop.

/// Maximum pending items in one notification coalescer queue.
pub(crate) const Const: usize =
	Common::Generated::TransportPolicy::gRPC_NOTIFICATION_QUEUE_CAPACITY;
