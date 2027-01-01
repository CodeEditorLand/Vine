//! # Vine::Multiplexer::Test::Support::ErrorResponse: an error generic response

pub(crate) fn Fn(Identifier: u64, Code: i32, Message: &str) -> GenericResponse {
	GenericResponse {
		error: Some(RpcError {
			code: Code,

			data: Vec::new(),

			message: Message.to_string(),
		}),

		request_identifier: Identifier,

		result: Vec::new(),
	}
}

use crate::Generated::{GenericResponse, RpcError};
