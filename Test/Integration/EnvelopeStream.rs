//! # Integration::EnvelopeStream: the streamed envelope response type

/// Stream of envelope results returned by the service stubs.
pub(super) type EnvelopeStream =
	Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

use std::pin::Pin;

use futures::Stream;

use tonic::Status;

use Vine::Generated::Envelope;
