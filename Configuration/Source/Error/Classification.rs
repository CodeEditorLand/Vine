//! # Error::Classification: is this failure the connection, or the call?
//!
//! ## What this is
//!
//! One rule for deciding whether a `tonic::Status` is evidence about the
//! transport or evidence about the operation.
//!
//! ## Why it exists
//!
//! `RecordSideCarFailure` counted every status as a connection failure, so an
//! `InvalidArgument` or a `PermissionDenied` from a healthy peer could evict
//! the client after ten calls. Only `Unavailable` says the transport is not
//! carrying calls; every other code is the peer answering.
//!
//! ## What it refuses
//!
//! - A guess from the message text: the classification reads the gRPC code.

/// What a status is evidence about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {

	/// The transport is not carrying calls (`Unavailable`).
	Transport,

	/// The peer answered and refused the call.
	Application,
}

/// Classify a status by its gRPC code.
pub fn Of(Status:&tonic::Status) -> Class {

	match Status.code() {
		tonic::Code::Unavailable => Class::Transport,

		_ => Class::Application,
	}
}

/// True only when the status is transport-level evidence.
pub fn IsTransportFailure(Status:&tonic::Status) -> bool {

	Of(Status) == Class::Transport
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn UnavailableIsTheTransport() {
		assert_eq!(Class::Transport, Of(&tonic::Status::unavailable("down")));
	}

	#[test]
	fn AnApplicationRefusalIsNotAConnectionFailure() {
		for Status in [
			tonic::Status::invalid_argument("bad"),

			tonic::Status::permission_denied("no"),

			tonic::Status::not_found("missing"),

			tonic::Status::cancelled("stopped"),

			tonic::Status::deadline_exceeded("late"),

			tonic::Status::internal("bug"),

			tonic::Status::resource_exhausted("full"),

			tonic::Status::unknown("?"),
		] {
			assert_eq!(Class::Application, Of(&Status), "{:?}", Status.code());

			assert!(!IsTransportFailure(&Status));
		}
	}
}
