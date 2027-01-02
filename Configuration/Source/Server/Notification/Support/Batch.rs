//! # Vine::Server::Notification::Actions::Support::Batch: bounded collection, bounded latency
//!
//! ## Contract
//!
//! - `Collect::Fn(<Receiver>, <Policy>, <SizeOf>) -> Option<(Vec<Item>,
//!   Reason)>`: waits for the first item, drains only items already queued with
//!   `try_recv`, then waits until `MaxDelay`, `MaxItems`, `MaxBytes`, or a
//!   closed channel; returns the batch and why it stopped.
//! - `OwnerKey::Fn(<Emitter>) -> usize`: stable pointer identity for one
//!   `Arc<dyn RendererEmitter>` so coalescer buffers keyed by it do not merge
//!   or cross-route two hosts.
//! - `Estimate::Fn(<Value>) -> usize`: bounded size estimate for a JSON value
//!   (text plus structural overhead) without serialising it again.
//! - `MUST` treat `MaxItems` and `MaxBytes` as hard stopping ceilings; both are
//!   checked as items are pushed.
//! - Refuses an unbounded batch: `MaxItems` and `MaxBytes` stop collection
//!   (mechanism: loop bounds and early returns).
//! - Refuses a silent drop: a closed channel returns buffered items with
//!   `Reason::BatchReason::Closed` (mechanism: `TryRecvError::Disconnected` /
//!   `recv` `None`).
//!
//! ## Limits
//!
//! - `MaxBytes` is a stopping ceiling, not a batch-size bound: the first item
//!   and the item that crosses the ceiling are included even when they exceed
//!   it.
//! - Does not serialise values or compute exact encoded sizes; `Estimate` is an
//!   approximation and `SizeOf` is supplied by the caller.
//! - Does not apply a domain reducer or emit; the caller does.
//! - `Collect` returns `None` only when the channel is closed and no item was
//!   waiting.
//!
//! Because: `recv_many` waits when the queue is empty, so the drain step
//! blocked until a second item arrived; `try_recv` drains only what is queued.

#[path = "Batch/Collect.rs"]
pub mod Collect;

#[path = "Batch/Estimate.rs"]
pub mod Estimate;

#[path = "Batch/OwnerKey.rs"]
pub mod OwnerKey;

#[path = "Batch/Policy.rs"]
pub mod Policy;

#[path = "Batch/Reason.rs"]
pub mod Reason;

#[path = "Batch/Source.rs"]
pub mod Source;
