//! # Vine::Error::Classification::Of: classify a status by its gRPC code
//!
//! ## Contract
//!
//! - `Fn(<Status>) -> Class::Enum`: reads the gRPC code; `Unavailable` is
//!   `Class::Enum::Transport`, every other code is
//!   `Class::Enum::Application`.
//! - `MUST NOT` guess from the message text.
//!
//! ## Limits
//!
//! - Does not inspect the message, the endpoint or call history.

/// Classify a status by its gRPC code.
pub fn Fn(Status:&tonic::Status) -> Class::Enum {
	match Status.code() {
		tonic::Code::Unavailable => Class::Enum::Transport,

		_ => Class::Enum::Application,
	}
}

#[cfg(test)]
mod Tests {

	#[test]
	fn UnavailableIsTheTransport() {
		assert_eq!(
			Class::Enum::Transport,
			Of(&tonic::Status::unavailable("down"))
		);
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
			assert_eq!(
				Class::Enum::Application,
				Of(&Status),
				"{:?}",
				Status.code()
			);

			assert!(!IsTransportFailure::Fn(&Status));
		}
	}

	use super::super::Class;
	use super::super::IsTransportFailure;

	use super::Fn as Of;
}

use super::Class;
