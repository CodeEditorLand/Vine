//! # Vine::Server::Notification::Support::Queue: the bounded notification capacity
//!
//! ## Contract
//!
//! - `Capacity`: `1024`; the bounded mpsc capacity every notification
//!   coalescer uses (`OutputChannelCoalesce`, `ProgressReport`,
//!   `DecorationTypeLifecycle`, `RegisterCommand`,
//!   `SetTextEditorDecorations`).
//!
//! ## Limits
//!
//! - Counts queued items, not bytes; each coalescer also bounds its batch
//!   bytes (`Limit::Const`, `Batch::Policy`).
//! - A full queue never blocks a handler: callers fall back to an inline emit
//!   or a logged drop.

/// Maximum pending items in one notification coalescer queue.
pub(crate) const Capacity:usize = 1024;
