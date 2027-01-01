//! # Vine::Multiplexer::Test::Support::Response: a successful empty generic response

pub(crate) fn Fn(Identifier: u64) -> GenericResponse {
	GenericResponse {
		error: None,

		request_identifier: Identifier,

		result: Vec::new(),
	}
}

use crate::Generated::GenericResponse;
