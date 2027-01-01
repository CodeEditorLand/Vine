//! # Vine::Multiplexer::Test::Decode::AValidJSONResultDecodes: a valid JSON result decodes

#[test]
fn Fn() {
	assert_eq!(
		DecodeResponse(GenericResponse {
			error: None,

			request_identifier: 1,

			result: serde_json::to_vec(&serde_json::json!({"ok":true}))
				.unwrap(),
		}),
		Ok(serde_json::json!({"ok":true}))
	);
}

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;
use crate::Generated::GenericResponse;
