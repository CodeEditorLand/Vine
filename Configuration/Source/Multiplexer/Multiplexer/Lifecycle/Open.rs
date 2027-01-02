//! # Vine::Multiplexer::Multiplexer::Lifecycle::Open: open the stream
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Client>) -> Result<Arc<Struct>, VineError>`:
//!   opens a bidirectional streaming channel against an existing
//!   `CocoonServiceClient`, spawns the read pump as a detached tokio task and
//!   registers the multiplexer in the global registry; returns once the stream
//!   is established.
//!
//! ## Limits
//!
//! - Spawns a detached task; `Close` aborts it.

impl MultiplexerMultiplexer {
	/// Open a bidirectional streaming channel against an existing
	/// `CocoonServiceClient`. Spawns the read pump as a detached
	/// tokio task and registers the multiplexer in the global
	/// registry. Returns once the stream is established.
	pub async fn Open(
		SideCarIdentifier: String,

		mut Client: CocoonServiceClient<tonic::transport::Channel>,
	) -> Result<Arc<Self>, VineError> {
		let (Sink, OutboundReceiver) =
			mpsc::channel::<Envelope>(Limits::SinkCapacity::Const);

		let mut Request =
			tonic::Request::new(ReceiverStream::new(OutboundReceiver));

		crate::Security::Token::AttachToken::Fn(&mut Request)?;

		let Response = V!(RPC_Error(
			Client.open_channel_from_mountain(Request).await,
			"OpenChannelFromMountain failed"
		))?;

		let InboundStream: Streaming<Envelope> = Response.into_inner();

		let SelfReference = Arc::new(Self {
			Closed: AtomicBool::new(false),

			Handler: Mutex::new(None),

			NextRequestIdentifier: AtomicU64::new(1),

			Pending: Pending::MultiplexerPending::New(
				Limits::MaxPending::Const,
			),

			ReadTask: Mutex::new(None),

			Reverse: Arc::new(Semaphore::new(Limits::MaxReverseTasks::Const)),

			SideCarIdentifier: SideCarIdentifier.clone(),

			Sink,
		});

		let SelfForReadPump = SelfReference.clone();

		let Handle = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				ReadPump::Fn(InboundStream, SelfForReadPump).await;
			},
		)
		.expect("Vine task requires a Tokio runtime");

		*SelfReference.ReadTask.lock() = Some(Handle);

		// Register globally so consumers can look us up.
		let _ = Registry::Multiplexers::Const
			.insert(SideCarIdentifier, SelfReference.clone());

		Ok(SelfReference)
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64},
};

use parking_lot::Mutex;
use tokio::sync::{Semaphore, mpsc};
use tokio_stream::wrappers::ReceiverStream;
use tonic::Streaming;

use crate::{
	Error::VineError::ErrorVineError as VineError,
	Generated::{Envelope, cocoon_service_client::CocoonServiceClient},
	Multiplexer::{State as Limits, State as Pending, Core as Registry, Core as Support::ReadPump},
};
use super::super::MultiplexerMultiplexer;
