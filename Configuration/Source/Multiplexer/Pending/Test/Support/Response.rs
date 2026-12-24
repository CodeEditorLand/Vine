//! # Vine::Multiplexer::Pending::Test::Support::Response: a successful empty generic response

pub(crate) fn Fn() -> GenericResponse {
	GenericResponse {
		error:None,

		request_identifier:0,

		result:Vec::new(),
	}
}

use crate::Generated::GenericResponse;
