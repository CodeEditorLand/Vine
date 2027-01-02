//! # Vine::Server::Notification::Actions::Support::Batch::Source::ImplUnboundedReceiver: unbounded source
//!
//! ## Contract
//!
//! - Implements `Source::BatchSourceTrait<Item>` for `UnboundedReceiver<Item>`
//!   by delegating `Recv` and `Try_Recv` to the receiver.
//!
//! ## Limits
//!
//! - Delegates only; no buffering policy of its own.

impl<Item: Send + 'static> BatchSourceTrait<Item> for UnboundedReceiver<Item> {
	fn Recv<'A>(
		&'A mut self,
	) -> Pin<Box<dyn Future<Output = Option<Item>> + Send + 'A>> {
		Box::pin(UnboundedReceiver::recv(self))
	}

	fn Try_Recv(&mut self) -> Result<Item, TryRecvError> {
		UnboundedReceiver::try_recv(self)
	}
}

use std::{future::Future, pin::Pin};

use tokio::sync::mpsc::{UnboundedReceiver, error::TryRecvError};

use super::BatchSourceTrait;
