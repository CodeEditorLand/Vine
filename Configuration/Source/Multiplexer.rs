//! # Vine::Multiplexer: bidirectional streaming for the Vine bus
//!
//! ## Contract
//!
//! - One bidirectional h2 stream per sidecar: inbound notifications fan out to
//!   `Client::PublishNotification`, responses route to the pending `oneshot`
//!   sender, reverse-RPC requests dispatch to the installed `RequestHandlerFn`,
//!   and `Cancel` settles the matching pending request.
//! - `Request(<Method>, <Parameters>, <Timeout>, <Cancel>) -> Result<Value,
//!   Delivery>`: one absolute deadline covers queue admission, serialisation
//!   and the response wait; a `Pending::Lease` removes the correlation entry on
//!   every exit, including a dropped future.
//! - `MUST NOT` retry: every failure is a typed `Delivery`, and only
//!   `NotAdmitted`/`NotSent` mean the frame never left.
//! - `MUST` bound the pending map (`MaxPending`) and the reverse-RPC task set
//!   (`MaxReverseTasks`).
//! - `MUST` remove a registry entry only when it is still its own instance:
//!   `DeregisterIf` compares with `Arc::ptr_eq`.
//! - Activated when `LAND_VINE_STREAMING=1` and the `multiplexer` feature are
//!   on.
//!
//! ## Limits
//!
//! - Success from `Notify` means local queue acceptance, not peer receipt.
//! - Does not guarantee that a delivered `Cancel` stopped the remote work.

use std::{
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
	time::Duration,
};

use bbtree::BBTreeMap;
use lazy_static::lazy_static;
use parking_lot::Mutex;
use serde_json::Value;
use tokio::sync::{Semaphore, mpsc, oneshot, watch};
use tokio_stream::wrappers::ReceiverStream;
use tonic::Streaming;

use crate::{
	Error::Delivery,
	Generated::{
		CancelOperationRequest,
		Envelope,
		GenericNotification,
		GenericRequest,
		GenericResponse,
		RpcError,
		cocoon_service_client::CocoonServiceClient,
		envelope::Payload,
	},
	dev_log,
};

pub mod Pending {
	//! # Vine::Multiplexer::Pending: bounded pending requests with RAII cleanup
	//!
	//! ## Contract
	//!
	//! - `Pending`: correlation map from request identifier to the one-shot
	//!   sender that wakes the awaiting caller, plus the hard ceiling `Limit`
	//!   on live entries.
	//! - `TryInsert(<Identifier>, <Sender>) -> Option<Lease>`: reserves a slot
	//!   and inserts; `None` once `Limit` entries are live or the identifier is
	//!   already present.
	//! - `Remove(<Identifier>) -> Option<Sender>`: removes the entry and
	//!   decrements the counter only when one was present; `MUST` be the only
	//!   place the counter is decremented.
	//! - `MUST` remove a live entry exactly once: a `Lease`'s `Drop` calls
	//!   `Remove`.
	//!
	//! ## Limits
	//!
	//! - `Len()` counts the map by scan; it is a diagnostic, not a snapshot
	//!   taken under the counter.
	//!
	//! Because: manual insert/remove on each exit path leaked an entry when a
	//! future was dropped while waiting for queue capacity; a `Lease` covers
	//! success, error, timeout, cancellation and task abort with one rule.

	use std::sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	};

	use bbtree::BBTreeMap;
	use tokio::sync::oneshot;

	use crate::Generated::GenericResponse;

	/// The pending-request correlation map.
	pub struct Pending {
		/// Live requests: identifier to the sender that wakes the caller.
		Map:BBTreeMap<u64, oneshot::Sender<GenericResponse>>,

		/// Hard ceiling on live entries.
		Limit:usize,

		/// Reserved slots, kept in step with `Map` by `TryInsert`/`Remove`.
		Used:AtomicUsize,
	}

	/// One live pending entry. Dropping it removes the entry and frees its
	/// slot.
	pub struct Lease {
		/// The map the entry was inserted into.
		Pending:Arc<Pending>,

		/// The identifier to remove on drop.
		Identifier:u64,
	}

	impl Pending {
		/// Create a map that admits at most `Limit` live entries.
		pub fn New(Limit:usize) -> Arc<Self> {
			Arc::new(Self {
				Limit,
				Map:BBTreeMap::new(),
				Used:AtomicUsize::new(0),
			})
		}

		/// Reserve a slot and insert the sender.
		///
		/// Returns `None` when the budget is exhausted; the caller refuses the
		/// request before anything is sent.
		pub fn TryInsert(
			self: &Arc<Self>,

			Identifier:u64,

			Sender:oneshot::Sender<GenericResponse>,
		) -> Option<Lease> {
			self.Used
				.try_update(Ordering::AcqRel, Ordering::Acquire, |Used| {
					if Used < self.Limit { Some(Used + 1) } else { None }
				})
				.ok()?;

			if self.Map.insert(Identifier, Sender).is_err() {
				self.Used.fetch_sub(1, Ordering::AcqRel);

				return None;
			}

			Some(Lease { Identifier, Pending:self.clone() })
		}

		/// Remove and return the sender for `Identifier`.
		pub fn Remove(
			&self,

			Identifier:u64,
		) -> Option<oneshot::Sender<GenericResponse>> {
			let Sender = self.Map.remove(&Identifier);

			if Sender.is_some() {
				self.Used.fetch_sub(1, Ordering::AcqRel);
			}

			Sender
		}

		/// Deliver one error response to every waiting caller and empty the
		/// map.
		pub fn FailAll(&self, Code:i32, Message:&str) {
			let mut Identifiers:Vec<u64> = Vec::new();

			let _ = self.Map.scan::<u64, ()>(.., |Key, _| {
				Identifiers.push(*Key);

				std::ops::ControlFlow::Continue(())
			});

			for Identifier in Identifiers {
				match self.Remove(Identifier) {
					Some(Sender) => {
						let _ = Sender.send(GenericResponse {
							error:Some(crate::Generated::RpcError {
								code:Code,

								data:Vec::new(),

								message:Message.to_string(),
							}),

							request_identifier:Identifier,

							result:Vec::new(),
						});
					},

					None => {},
				}
			}
		}

		/// The number of live entries.
		pub fn Len(&self) -> usize {
			let mut Count = 0usize;

			let _ = self.Map.scan::<u64, ()>(.., |_, _| {
				Count += 1;

				std::ops::ControlFlow::Continue(())
			});

			Count
		}

		/// True when no request is waiting.
		pub fn IsEmpty(&self) -> bool { self.Map.is_empty() }
	}

	impl Drop for Lease {
		fn drop(&mut self) { self.Pending.Remove(self.Identifier); }
	}

	#[cfg(test)]
	mod Tests {
		use super::*;

		fn Response() -> GenericResponse {
			GenericResponse {
				error:None,

				request_identifier:0,

				result:Vec::new(),
			}
		}

		#[test]
		fn InsertAndRemoveReleasesTheSlot() {
			let Pending = Pending::New(1);

			let Lease =
				Pending.TryInsert(1, oneshot::channel().0).expect("admitted");

			assert_eq!(Pending.Len(), 1);

			drop(Lease);

			assert_eq!(Pending.Len(), 0);

			assert_eq!(Pending.Used.load(Ordering::Acquire), 0);
		}

		#[test]
		fn TheBudgetIsAHardCeiling() {
			let Pending = Pending::New(2);

			let _First =
				Pending.TryInsert(1, oneshot::channel().0).expect("first");

			let _Second =
				Pending.TryInsert(2, oneshot::channel().0).expect("second");

			assert!(Pending.TryInsert(3, oneshot::channel().0).is_none());

			assert_eq!(Pending.Len(), 2);
		}

		#[test]
		fn DroppingTheReceiverDoesNotLeakTheSlot() {
			let Pending = Pending::New(1);

			let (Sender, Receiver) = oneshot::channel();

			let Lease = Pending.TryInsert(7, Sender).expect("admitted");

			drop(Receiver);

			drop(Lease);

			assert!(Pending.TryInsert(8, oneshot::channel().0).is_some());
		}

		#[test]
		fn FailAllWakesEveryWaiterWithTheError() {
			let Pending = Pending::New(4);

			let (FirstSender, mut FirstReceiver) = oneshot::channel();

			let (SecondSender, mut SecondReceiver) = oneshot::channel();

			let _First = Pending.TryInsert(1, FirstSender).expect("first");

			let _Second = Pending.TryInsert(2, SecondSender).expect("second");

			Pending.FailAll(-32099, "stream closed");

			let First = FirstReceiver.try_recv().expect("first woken");

			let Second = SecondReceiver.try_recv().expect("second woken");

			assert_eq!(
				First.error.as_ref().map(|Error| Error.code),
				Some(-32099)
			);

			assert_eq!(
				Second.error.as_ref().map(|Error| Error.code),
				Some(-32099)
			);

			assert!(Pending.IsEmpty());
		}

		#[test]
		fn RemovingAnUnknownIdentifierIsANoOp() {
			let Pending = Pending::New(1);

			assert!(Pending.Remove(99).is_none());

			assert_eq!(Pending.Used.load(Ordering::Acquire), 0);
		}

		#[test]
		fn AResponseCanBeDeliveredThroughTheLease() {
			let Pending = Pending::New(1);

			let (Sender, Receiver) = oneshot::channel();

			let _Lease = Pending.TryInsert(1, Sender).expect("admitted");

			let Delivered = Pending.Remove(1).expect("present");

			Delivered.send(Response()).expect("receiver alive");

			assert!(Receiver.blocking_recv().is_ok());
		}
	}
}

/// Outbound queue capacity per multiplexer, in frames. Combined with
/// [`MaxFrameBytes`] this is the declared worst-case queue residency; it is a
/// ceiling, not a memory guarantee, and a byte-aware admission policy belongs
/// to the transport owner (Mist/Echo).
const SinkCapacity:usize = crate::Policy::SinkCapacity;

/// The largest encoded envelope this multiplexer admits.
const MaxFrameBytes:usize = crate::Policy::MaxMessageBytes;

/// The largest number of concurrently pending requests.
const MaxPending:usize = crate::Policy::MaxPendingRequests;

/// The largest number of concurrently executing inbound reverse-RPC requests.
const MaxReverseTasks:usize = crate::Policy::MaxReverseTasks;

/// How long a cancellation frame may wait for queue capacity.
const CancelBudget:Duration = Duration::from_secs(1);

/// How long a notification may wait for queue capacity.
const NotifyBudget:Duration = Duration::from_secs(5);

/// gRPC `CANCELLED`.
const CodeCanceled:i32 = 1;

/// gRPC `RESOURCE_EXHAUSTED`.
const CodeOverloaded:i32 = 8;

/// gRPC `UNIMPLEMENTED`.
const CodeUnimplemented:i32 = 12;

/// Synthetic: the peer's stream closed.
const CodeStreamClosed:i32 = -32099;

/// Synthetic: this side closed the stream.
const CodeLocalClose:i32 = -32098;

/// Handler for inbound reverse-RPC `Request` frames. The embedder
/// (Mountain) installs one process-wide via
/// [`Multiplexer::InstallRequestHandler`]; the read pump invokes it for
/// every inbound `Payload::Request` and pushes the returned
/// `GenericResponse` back over the stream under the original
/// correlation id.
pub type RequestHandlerFn = Arc<
	dyn Fn(
			GenericRequest,
		) -> futures::future::BoxFuture<'static, GenericResponse>
		+ Send
		+ Sync,
>;

/// One multiplexer per sidecar connection. Holds the outbound sink,
/// the pending-request correlation map, and a shared-state shutdown
/// flag.
pub struct Multiplexer {
	/// Which sidecar this stream is paired with.
	SideCarIdentifier:String,

	/// Outbound frame queue, bounded by `SinkCapacity`.
	Sink:mpsc::Sender<Envelope>,

	/// Correlation map for outbound requests awaiting a response.
	Pending:Arc<Pending::Pending>,

	/// Next correlation identifier; `AllocateIdentifier` refuses `u64::MAX`.
	NextRequestIdentifier:AtomicU64,

	/// Set once the stream closed locally or by the read pump.
	Closed:AtomicBool,

	/// Permits bounding concurrent inbound reverse-RPC tasks.
	Reverse:Arc<Semaphore>,

	/// Per-instance reverse-RPC handler, preferred over `REQUEST_HANDLER`.
	Handler:Mutex<Option<RequestHandlerFn>>,

	/// Handle of the detached read pump, aborted by `Close`.
	ReadTask:Mutex<Option<tokio::task::JoinHandle<()>>>,
}

lazy_static! {

	/// Process-wide registry, one entry per sidecar identifier.
	/// Lookup site for `SendNotification` / `SendRequest` to consult
	/// when `LAND_VINE_STREAMING=1`.
	static ref MULTIPLEXERS:BBTreeMap<String, Arc<Multiplexer>> = BBTreeMap::new();

	/// Process-wide reverse-RPC request handler. Read lazily by every
	/// read pump on each inbound `Request` frame so installation order
	/// relative to `Open` does not matter.
	static ref REQUEST_HANDLER:Mutex<Option<RequestHandlerFn>> = Mutex::new(None);
}

impl Multiplexer {
	/// Open a bidirectional streaming channel against an existing
	/// `CocoonServiceClient`. Spawns the read pump as a detached
	/// tokio task and registers the multiplexer in the global
	/// registry. Returns once the stream is established.
	pub async fn Open(
		SideCarIdentifier:String,

		mut Client:CocoonServiceClient<tonic::transport::Channel>,
	) -> Result<Arc<Self>, crate::Error::VineError> {
		let (Sink, OutboundReceiver) = mpsc::channel::<Envelope>(SinkCapacity);

		let OutboundStream = ReceiverStream::new(OutboundReceiver);

		let mut Request = tonic::Request::new(OutboundStream);

		crate::Security::AttachToken(&mut Request)?;

		let Response = V!(RPC_Error(
			Client.open_channel_from_mountain(Request).await,
			"OpenChannelFromMountain failed"
		))?;

		let InboundStream:Streaming<Envelope> = Response.into_inner();

		let SelfReference = Arc::new(Self {
			Closed:AtomicBool::new(false),

			Handler:Mutex::new(None),

			NextRequestIdentifier:AtomicU64::new(1),

			Pending:Pending::Pending::New(MaxPending),

			ReadTask:Mutex::new(None),

			Reverse:Arc::new(Semaphore::new(MaxReverseTasks)),

			SideCarIdentifier:SideCarIdentifier.clone(),

			Sink,
		});

		let SelfForReadPump = SelfReference.clone();

		let Handle = tokio::spawn(async move {
			ReadPump(InboundStream, SelfForReadPump).await;
		});

		*SelfReference.ReadTask.lock() = Some(Handle);

		// Register globally so consumers can look us up.
		let _ = MULTIPLEXERS.insert(SideCarIdentifier, SelfReference.clone());

		Ok(SelfReference)
	}

	/// Look up the multiplexer for a sidecar. Returns `None` if no
	/// streaming connection has been opened for that sidecar (the
	/// caller should fall back to the unary path).
	pub fn Lookup(SideCarIdentifier:&str) -> Option<Arc<Self>> {
		MULTIPLEXERS.get_cloned(SideCarIdentifier)
	}

	/// Drop the registry entry unconditionally.
	///
	/// Legacy: prefer [`Multiplexer::DeregisterIf`], which cannot remove a
	/// newer generation's entry.
	pub fn Deregister(SideCarIdentifier:&str) {
		MULTIPLEXERS.remove(SideCarIdentifier);
	}

	/// Drop the registry entry only if it is still `Instance`.
	pub fn DeregisterIf(SideCarIdentifier:&str, Instance:&Arc<Self>) {
		let IsSameInstance = MULTIPLEXERS
			.read(SideCarIdentifier, |_, Existing| {
				Arc::ptr_eq(Existing, Instance)
			})
			.unwrap_or(false);

		if IsSameInstance {
			MULTIPLEXERS.remove(SideCarIdentifier);
		}
	}

	/// Install the process-wide handler for inbound reverse-RPC
	/// `Request` frames. The Multiplexer cannot depend on the
	/// embedder's dispatch tree, so the embedder injects it here
	/// (Mountain does this at gRPC-service construction). Replaces any
	/// previously installed handler.
	pub fn InstallRequestHandler(Handler:RequestHandlerFn) {
		*REQUEST_HANDLER.lock() = Some(Handler);
	}

	/// Install a handler for this multiplexer only.
	///
	/// The read pump prefers an instance handler over the process-wide one, so
	/// two sessions can dispatch reverse requests to different implementations.
	pub fn InstallHandler(&self, Handler:RequestHandlerFn) {
		*self.Handler.lock() = Some(Handler);
	}

	/// Send a notification frame (fire-and-forget).
	///
	/// Success means the frame was accepted by the local queue. It is not proof
	/// that the peer received or applied the notification.
	pub async fn Notify(
		&self,

		Method:String,

		Parameters:Value,
	) -> Result<(), Delivery> {
		if self.Closed.load(Ordering::Acquire) {
			return Err(Delivery::StreamClosed(format!(
				"multiplexer for '{}' is closed",
				self.SideCarIdentifier
			)));
		}

		V!(Delivery_NotAdmitted(crate::Transfer::Envelope::ValidateMethod(
			&Method
		)))?;

		let Bytes =
			V!(Delivery_Serialization(serde_json::to_vec(&Parameters)))?;

		let Frame = Envelope {
			channel_id:0,

			payload:Some(Payload::Notification(GenericNotification {
				method:Method,

				parameter:Bytes,
			})),
		};

		V!(Delivery_NotAdmitted(
			crate::Transfer::Envelope::ValidateWholeMessage(
				&Frame,
				MaxFrameBytes
			)
		))?;

		// Fast path: the channel usually has room, and `timeout` registers a
		// timer entry per notification even when the send completes
		// immediately. Only a full queue arms the budget.
		match self.Sink.try_send(Frame) {
			Ok(()) => Ok(()),

			Err(mpsc::error::TrySendError::Closed(_)) => {
				Err(Delivery::NotSent(
					"sink closed before the frame was sent".into(),
				))
			},

			Err(mpsc::error::TrySendError::Full(Frame)) => {
				match tokio::time::timeout(NotifyBudget, self.Sink.send(Frame))
					.await
				{
					Ok(Ok(())) => Ok(()),

					Ok(Err(_)) => {
						Err(Delivery::NotSent(
							"sink closed before the frame was sent".into(),
						))
					},

					Err(_) => {
						Err(Delivery::NotSent(
							"notification queue did not admit the frame in \
							 time"
								.into(),
						))
					},
				}
			},
		}
	}

	/// Send a request and await the matching response.
	///
	/// One absolute deadline covers queue admission, serialisation and the
	/// response wait. The pending entry is removed by its lease on every exit,
	/// including a dropped future.
	pub async fn Request(
		&self,

		Method:String,

		Parameters:Value,

		Timeout:Duration,

		mut Cancel:watch::Receiver<bool>,
	) -> Result<Value, Delivery> {
		if self.Closed.load(Ordering::Acquire) {
			return Err(Delivery::StreamClosed(format!(
				"multiplexer for '{}' is closed",
				self.SideCarIdentifier
			)));
		}

		V!(Delivery_NotAdmitted(crate::Transfer::Envelope::ValidateMethod(
			&Method
		)))?;

		let Bytes =
			V!(Delivery_Serialization(serde_json::to_vec(&Parameters)))?;

		let Identifier = V!(Delivery_Required(
			self.AllocateIdentifier(),
			"request identifier space exhausted without a free slot"
		))?;

		let (Tx, Rx) = oneshot::channel();

		// Held for the whole call: dropping it removes the correlation entry.
		let _Lease =
			self.Pending.TryInsert(Identifier, Tx).ok_or_else(|| {
				Delivery::NotAdmitted(format!(
					"pending-request budget of {} is exhausted",
					MaxPending
				))
			})?;

		let Frame = Envelope {
			channel_id:0,

			payload:Some(Payload::Request(GenericRequest {
				method:Method.clone(),

				parameter:Bytes,

				request_identifier:Identifier,
			})),
		};

		V!(Delivery_NotAdmitted(
			crate::Transfer::Envelope::ValidateWholeMessage(
				&Frame,
				MaxFrameBytes
			)
		))?;

		if *Cancel.borrow() {
			return Err(Delivery::CanceledBeforeSend);
		}

		let Deadline = tokio::time::Instant::now() + Timeout;

		// One pinned timer for both the admission wait and the response wait:
		// `timeout_at` plus a separate `sleep_until` registered two timers for
		// the same deadline.
		let DeadlineTimer = tokio::time::sleep_until(Deadline);

		tokio::pin!(DeadlineTimer);

		// Queue admission is part of the deadline, not outside it.
		tokio::select! {
			biased;

			_ = WaitForCancel(&mut Cancel) => {
				return Err(Delivery::CanceledBeforeSend);
			},

			Admitted = self.Sink.send(Frame) => {
				match Admitted {
					Ok(()) => {},

					Err(_) => {
						return Err(Delivery::NotSent(
							"sink closed before the frame was sent".into(),
						));
					},
				}
			},

			_ = &mut DeadlineTimer => {
				return Err(Delivery::NotSent(
					"deadline elapsed while waiting for queue capacity".into(),
				));
			},
		}

		// The frame may have reached the peer from here on: every outcome is
		// either a terminal result or ambiguous.
		let Outcome = tokio::select! {
			biased;

			_ = WaitForCancel(&mut Cancel) => Outcome::Canceled,

			Response = Rx => Outcome::Response(Response),

			_ = &mut DeadlineTimer => Outcome::TimedOut,
		};

		match Outcome {
			Outcome::Response(Ok(Response)) => {
				if Response.request_identifier != Identifier {
					return Err(Delivery::ProtocolViolation(format!(
						"response id {} does not match pending id {}",
						Response.request_identifier, Identifier
					)));
				}

				DecodeResponse(Response)
			},

			Outcome::Response(Err(_)) => {
				Err(Delivery::StreamClosed(
					"response sender dropped before a response arrived".into(),
				))
			},

			Outcome::TimedOut => {
				self.SendCancel(Identifier).await;

				Err(Delivery::Timeout {
					Milliseconds:Timeout.as_millis() as u64,
				})
			},

			Outcome::Canceled => {
				self.SendCancel(Identifier).await;

				Err(Delivery::CanceledAfterSend)
			},
		}
	}

	/// Send a Cancel frame asking the peer to abort an in-flight
	/// request matching `RequestIdentifier`, and drop the local pending entry.
	///
	/// Delivery of the cancel is not proof that the remote work stopped.
	pub async fn Cancel(&self, RequestIdentifier:u64) -> Result<(), Delivery> {
		self.Pending.Remove(RequestIdentifier);

		if self.Closed.load(Ordering::Acquire) {
			return Err(Delivery::StreamClosed(
				"multiplexer is already closed".into(),
			));
		}

		let Frame = Envelope {
			channel_id:0,

			payload:Some(Payload::Cancel(CancelOperationRequest {
				request_identifier_to_cancel:RequestIdentifier,
			})),
		};

		match tokio::time::timeout(CancelBudget, self.Sink.send(Frame)).await {
			Ok(Ok(())) => Ok(()),

			Ok(Err(_)) => {
				Err(Delivery::NotSent("cancel frame was not admitted".into()))
			},

			Err(_) => {
				Err(Delivery::NotSent(
					"cancel frame exceeded its budget".into(),
				))
			},
		}
	}

	/// Close this multiplexer: stop the read pump, settle every waiting
	/// request with a typed `StreamClosed`, and remove the registry entry only
	/// if it is still this instance.
	pub fn Close(self: &Arc<Self>) {
		if self.Closed.swap(true, Ordering::AcqRel) {
			return;
		}

		match self.ReadTask.lock().take() {
			Some(Handle) => {
				Handle.abort();
			},

			None => {},
		}

		self.Pending.FailAll(CodeLocalClose, "multiplexer closed locally");

		Self::DeregisterIf(&self.SideCarIdentifier, self);

		dev_log!(
			"grpc",
			"[Vine::Multiplexer] closed locally sidecar={}",
			self.SideCarIdentifier
		);
	}

	/// Close every registered multiplexer. Used on process shutdown.
	pub fn CloseAll() {
		let Instances:Vec<Arc<Self>> = MULTIPLEXERS
			.range_cloned::<String, _>(..)
			.map(|(_, Instance)| Instance)
			.collect();

		for Instance in Instances {
			Instance.Close();
		}
	}

	/// Check whether the multiplexed stream has been closed by the remote
	/// side-car (or shut down locally). `true` means no further I/O will be
	/// attempted on this channel.
	pub fn IsClosed(&self) -> bool { self.Closed.load(Ordering::Acquire) }

	/// Borrow the side-car identifier that identifies which remote endpoint
	/// this multiplexer is paired with.
	pub fn SideCarIdentifierBorrow(&self) -> &str { &self.SideCarIdentifier }

	/// The number of requests currently waiting for a response.
	pub fn PendingCount(&self) -> usize { self.Pending.Len() }

	/// Send a cancel frame for `Identifier`, ignoring the delivery result.
	async fn SendCancel(&self, Identifier:u64) {
		let _ = self.Cancel(Identifier).await;
	}

	/// Allocate the next correlation identifier, refusing exhaustion instead of
	/// wrapping onto a live request.
	fn AllocateIdentifier(&self) -> Option<u64> {
		let mut Current = self.NextRequestIdentifier.load(Ordering::Acquire);

		loop {
			if Current == u64::MAX {
				return None;
			}

			match self.NextRequestIdentifier.compare_exchange_weak(
				Current,
				Current + 1,
				Ordering::AcqRel,
				Ordering::Acquire,
			) {
				Ok(_) => return Some(Current),

				Err(Observed) => Current = Observed,
			}
		}
	}
}

/// Which branch of the response wait won in `Request`.
enum Outcome {
	/// A response arrived, or the pending sender was dropped.
	Response(Result<GenericResponse, oneshot::error::RecvError>),

	/// The absolute deadline elapsed.
	TimedOut,

	/// The caller's cancel signal fired.
	Canceled,
}

/// Classify one response envelope.
///
/// The error arm is read first: an error-only response with empty result must
/// not become a JSON decode failure that loses the structured remote error.
fn DecodeResponse(Response:GenericResponse) -> Result<Value, Delivery> {
	match Response.error {
		Some(Error) => {
			return Err(match Error.code {
				CodeCanceled => Delivery::RemoteCancelled,

				CodeStreamClosed | CodeLocalClose => {
					Delivery::StreamClosed(Error.message)
				},

				Code => Delivery::RemoteRefused { Code, Message:Error.message },
			});
		},

		None => {},
	}

	if Response.result.is_empty() {
		return Ok(Value::Null);
	}

	serde_json::from_slice::<Value>(&Response.result).map_err(|Error| {
		Delivery::ProtocolViolation(format!("result is not JSON: {}", Error))
	})
}

/// Resolve once `Signal` is `true`.
///
/// A dropped sender parks the future forever instead of returning, so a closed
/// cancel channel is not mistaken for a cancellation.
async fn WaitForCancel(Signal:&mut watch::Receiver<bool>) {
	loop {
		if *Signal.borrow_and_update() {
			return;
		}

		if Signal.changed().await.is_err() {
			std::future::pending::<()>().await;
		}
	}
}

/// Drains the inbound side of the bidirectional stream.
///
/// Notifications fan out to the process-wide broadcast; responses wake the
/// parked `Request` future; cancellations settle the matching pending request;
/// reverse-RPC requests dispatch to the installed [`RequestHandlerFn`] on a
/// bounded task. A malformed frame is logged and skipped, never mapped to a
/// null value.
async fn ReadPump(mut Stream:Streaming<Envelope>, State:Arc<Multiplexer>) {
	use futures_util::StreamExt;

	while let Some(FrameResult) = Stream.next().await {
		let Frame = V!(Take_Ok(FrameResult, Frame, Status, {
			dev_log!(
				"grpc",
				"[Vine::Multiplexer] read err on {}: {}",
				State.SideCarIdentifier,
				Status
			);

			break;
		}));

		let Payload = V!(Take_Some_Or(Frame.payload, Payload, {
			dev_log!(
				"grpc",
				"warn: [Vine::Multiplexer] dropping envelope with no payload \
				 sidecar={}",
				State.SideCarIdentifier
			);

			continue;
		}));

		match Payload {
			Payload::Notification(Notification) => {
				let Parameters:Value = if Notification.parameter.is_empty() {
					Value::Null
				} else {
					V!(Take_Ok(
						serde_json::from_slice(&Notification.parameter),
						Value,
						Error,
						{
							dev_log!(
								"grpc",
								"warn: [Vine::Multiplexer] malformed \
								 notification method={} sidecar={}: {}",
								Notification.method,
								State.SideCarIdentifier,
								Error
							);

							continue;
						}
					))
				};

				crate::Client::PublishNotification::Fn(
					&State.SideCarIdentifier,
					&Notification.method,
					&Parameters,
					crate::Client::NotificationFrame::Direction::Inbound,
				);
			},

			Payload::Response(Response) => {
				match State.Pending.Remove(Response.request_identifier) {
					Some(Sender) => {
						let _ = Sender.send(Response);
					},

					None => {
						dev_log!(
							"grpc",
							"warn: [Vine::Multiplexer] response id={} has no \
							 pending entry sidecar={}",
							Response.request_identifier,
							State.SideCarIdentifier
						);
					},
				}
			},

			Payload::Request(Request) => {
				let RequestIdentifier = Request.request_identifier;

				let Handler = State
					.Handler
					.lock()
					.clone()
					.or_else(|| REQUEST_HANDLER.lock().clone());

				let Handler = V!(Let_Some(Handler, Handler, {
					SendErrorResponse(
						&State,
						RequestIdentifier,
						CodeUnimplemented,
						"no reverse request handler is installed",
					);

					continue;
				}));

				let Permit = V!(Take_Ok_Or(
					State.Reverse.clone().try_acquire_owned(),
					Permit,
					_,
					{
						SendErrorResponse(
							&State,
							RequestIdentifier,
							CodeOverloaded,
							"reverse request budget is exhausted",
						);

						continue;
					}
				));

				let Sink = State.Sink.clone();

				let SideCarIdentifier = State.SideCarIdentifier.clone();

				let ResponseFuture = Handler(Request);

				tokio::spawn(async move {
					// The permit is released when this task ends.
					let _Permit = Permit;

					let mut Response = ResponseFuture.await;

					if Response.request_identifier != RequestIdentifier {
						dev_log!(
							"grpc",
							"warn: [Vine::Multiplexer] handler returned id={} \
							 for request id={}; refusing the mismatched \
							 correlation",
							Response.request_identifier,
							RequestIdentifier
						);

						Response.request_identifier = RequestIdentifier;
					}

					let Frame = Envelope {
						channel_id:0,

						payload:Some(Payload::Response(Response)),
					};

					if Sink.send(Frame).await.is_err() {
						dev_log!(
							"grpc",
							"[Vine::Multiplexer] sink closed before response \
							 id={} sidecar={}",
							RequestIdentifier,
							SideCarIdentifier
						);
					}
				});
			},

			Payload::Cancel(Cancel) => {
				match State.Pending.Remove(Cancel.request_identifier_to_cancel)
				{
					Some(Sender) => {
						let _ = Sender.send(GenericResponse {
							error:Some(RpcError {
								code:CodeCanceled,

								data:Vec::new(),

								message:"cancelled by peer".into(),
							}),

							request_identifier:Cancel
								.request_identifier_to_cancel,

							result:Vec::new(),
						});
					},

					None => {
						dev_log!(
							"grpc",
							"warn: [Vine::Multiplexer] cancel id={} has no \
							 pending entry sidecar={}",
							Cancel.request_identifier_to_cancel,
							State.SideCarIdentifier
						);
					},
				}
			},
		}
	}

	State.Closed.store(true, Ordering::Release);

	// Settle every waiting caller with an explicit, typed outcome.
	State.Pending.FailAll(CodeStreamClosed, "stream closed");

	Multiplexer::DeregisterIf(&State.SideCarIdentifier, &State);

	dev_log!(
		"grpc",
		"[Vine::Multiplexer] closed sidecar={}",
		State.SideCarIdentifier
	);
}

/// Queue an error `Response` frame for `RequestIdentifier` on a detached task.
///
/// Used when an inbound reverse-RPC request is refused before a handler runs
/// (no handler installed, or the reverse-task budget is exhausted); the send
/// result is discarded.
fn SendErrorResponse(
	State:&Arc<Multiplexer>,

	RequestIdentifier:u64,

	Code:i32,

	Message:&str,
) {
	let Frame = Envelope {
		channel_id:0,

		payload:Some(Payload::Response(GenericResponse {
			error:Some(RpcError {
				code:Code,

				data:Vec::new(),

				message:Message.to_string(),
			}),

			request_identifier:RequestIdentifier,

			result:Vec::new(),
		})),
	};

	let Sink = State.Sink.clone();

	tokio::spawn(async move {
		let _ = Sink.send(Frame).await;
	});
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Response(Identifier:u64) -> GenericResponse {
		GenericResponse {
			error:None,

			request_identifier:Identifier,

			result:Vec::new(),
		}
	}

	fn ErrorResponse(
		Identifier:u64,

		Code:i32,

		Message:&str,
	) -> GenericResponse {
		GenericResponse {
			error:Some(RpcError {
				code:Code,

				data:Vec::new(),

				message:Message.to_string(),
			}),

			request_identifier:Identifier,

			result:Vec::new(),
		}
	}

	#[test]
	fn AnErrorOnlyResponseKeepsTheRemoteError() {
		let Decoded =
			DecodeResponse(ErrorResponse(1, -32601, "no such method"));

		assert_eq!(
			Decoded,
			Err(Delivery::RemoteRefused {
				Code:-32601,
				Message:"no such method".to_string(),
			})
		);
	}

	#[test]
	fn AnErrorWithAnEmptyResultIsNotADecodeFailure() {
		let Decoded = DecodeResponse(ErrorResponse(1, 3, "bad arguments"));

		assert!(!matches!(Decoded, Err(Delivery::ProtocolViolation(_))));
	}

	#[test]
	fn AnEmptySuccessfulResultIsNull() {
		assert_eq!(DecodeResponse(Response(1)), Ok(Value::Null));
	}

	#[test]
	fn AValidJSONResultDecodes() {
		let Frame = GenericResponse {
			error:None,

			request_identifier:1,

			result:serde_json::to_vec(&serde_json::json!({"ok":true})).unwrap(),
		};

		assert_eq!(DecodeResponse(Frame), Ok(serde_json::json!({"ok":true})));
	}

	#[test]
	fn AnInvalidJSONResultIsAProtocolViolation() {
		let Frame = GenericResponse {
			error:None,

			request_identifier:1,

			result:vec![0xFF, 0xFE],
		};

		assert!(matches!(
			DecodeResponse(Frame),
			Err(Delivery::ProtocolViolation(_))
		));
	}

	#[test]
	fn APeerCancellationIsTyped() {
		assert_eq!(
			DecodeResponse(ErrorResponse(1, CodeCanceled, "cancelled by peer")),
			Err(Delivery::RemoteCancelled)
		);
	}

	#[test]
	fn AStreamClosureIsNotARemoteRefusal() {
		assert_eq!(
			DecodeResponse(ErrorResponse(1, CodeStreamClosed, "stream closed")),
			Err(Delivery::StreamClosed("stream closed".to_string()))
		);

		assert_eq!(
			DecodeResponse(ErrorResponse(1, CodeLocalClose, "closed locally")),
			Err(Delivery::StreamClosed("closed locally".to_string()))
		);
	}

	#[test]
	fn OnlyNotAdmittedAndNotSentAreSafeToReplay() {
		assert!(Delivery::NotAdmitted("full".into()).IsSafeToFallback());

		assert!(Delivery::NotSent("closed".into()).IsSafeToFallback());

		assert!(!Delivery::Timeout { Milliseconds:1 }.IsSafeToFallback());

		assert!(
			!Delivery::RemoteRefused { Code:1, Message:"x".into() }
				.IsSafeToFallback()
		);

		assert!(!Delivery::StreamClosed("gone".into()).IsSafeToFallback());

		assert!(!Delivery::CanceledAfterSend.IsSafeToFallback());
	}

	fn Fixture(Name:&str) -> Arc<Multiplexer> {
		let (Sink, _Receiver) = mpsc::channel(1);

		Arc::new(Multiplexer {
			Closed:AtomicBool::new(false),

			Handler:Mutex::new(None),

			NextRequestIdentifier:AtomicU64::new(1),

			Pending:Pending::Pending::New(4),

			ReadTask:Mutex::new(None),

			Reverse:Arc::new(Semaphore::new(1)),

			SideCarIdentifier:Name.to_string(),

			Sink,
		})
	}

	#[test]
	fn AStaleInstanceCannotRemoveTheNewEntry() {
		let Old = Fixture("cocoon-main");

		let New = Fixture("cocoon-main");

		let _ = MULTIPLEXERS.insert("cocoon-main".to_string(), New.clone());

		Multiplexer::DeregisterIf("cocoon-main", &Old);

		assert!(
			MULTIPLEXERS
				.read("cocoon-main", |_, Entry| Arc::ptr_eq(Entry, &New))
				.unwrap_or(false),
			"the old instance removed the new generation"
		);

		Multiplexer::DeregisterIf("cocoon-main", &New);

		assert!(!MULTIPLEXERS.contains_key("cocoon-main"));
	}

	#[test]
	fn IdentifierAllocationNeverReturnsZero() {
		let Instance = Fixture("ids");

		let First = Instance.AllocateIdentifier().expect("first");

		let Second = Instance.AllocateIdentifier().expect("second");

		assert_eq!(First, 1);

		assert_eq!(Second, 2);
	}

	#[test]
	fn ExhaustedIdentifiersAreRefused() {
		let Instance = Fixture("ids");

		Instance.NextRequestIdentifier.store(u64::MAX, Ordering::Release);

		assert!(Instance.AllocateIdentifier().is_none());
	}
}
