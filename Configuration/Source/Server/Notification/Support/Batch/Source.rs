//! # Vine::Server::Notification::Actions::Support::Batch::Source: a batchable receiver
//!
//! ## Contract
//!
//! - `Trait<Item>`: a receiver the batch collector can read from; both the
//!   bounded and the unbounded tokio mpsc receivers implement it.
//! - `Recv`: wait for the next item; `None` when the channel is closed and
//!   empty.
//! - `Try_Recv`: take an already-queued item without waiting.
//!
//! ## Limits
//!
//! - Only the two tokio mpsc receivers are implemented here.

/// A receiver the batch collector can read from: both the bounded and the
/// unbounded tokio mpsc receivers implement it.
pub trait BatchSourceTrait<Item> {
	/// Wait for the next item; `None` when the channel is closed and empty.
	fn Recv<'A>(
		&'A mut self,
	) -> Pin<Box<dyn Future<Output = Option<Item>> + Send + 'A>>;

	/// Take an already-queued item without waiting.
	fn Try_Recv(&mut self) -> Result<Item, TryRecvError>;
}

#[path = "Source/ImplReceiver.rs"]
pub mod ImplReceiver;

#[path = "Source/ImplUnboundedReceiver.rs"]
pub mod ImplUnboundedReceiver;

use std::{future::Future, pin::Pin};

use tokio::sync::mpsc::error::TryRecvError;
