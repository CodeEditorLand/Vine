//! # Vine::Multiplexer::Test::Support::Fixture: a multiplexer instance backed by a closed channel

pub(crate) fn Fn(Name: &str) -> Arc<MultiplexerMultiplexer> {
	let (Sink, _Receiver) = mpsc::channel(1);

	Arc::new(MultiplexerMultiplexer {
		Closed: AtomicBool::new(false),

		Handler: Mutex::new(None),

		NextRequestIdentifier: AtomicU64::new(1),

		Pending: Pending::MultiplexerPending::New(4),

		ReadTask: Mutex::new(None),

		Reverse: Arc::new(Semaphore::new(1)),

		SideCarIdentifier: Name.to_string(),

		Sink,
	})
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64, Ordering},
};

use parking_lot::Mutex;
use tokio::sync::{Semaphore, mpsc};

use crate::Multiplexer::{Core as Multiplexer::MultiplexerMultiplexer, State as Pending};
