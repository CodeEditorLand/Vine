//! # Vine::Multiplexer::Test::Support::Fixture: a multiplexer instance backed by a closed channel

pub(crate) fn Fn(Name:&str) -> Arc<Struct> {
	let (Sink, _Receiver) = mpsc::channel(1);

	Arc::new(Struct {
		Closed:AtomicBool::new(false),

		Handler:Mutex::new(None),

		NextRequestIdentifier:AtomicU64::new(1),

		Pending:Pending::Struct::New(4),

		ReadTask:Mutex::new(None),

		Reverse:Arc::new(Semaphore::new(1)),

		SideCarIdentifier:Name.to_string(),

		Sink,
	})
}

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use parking_lot::Mutex;
use tokio::sync::{Semaphore, mpsc};

use crate::Multiplexer::{
	Multiplexer::Struct,
	Pending,
};
