//! # Vine::Multiplexer::Test::Decode::AnEmptySuccessfulResultIsNull: an empty successful result decodes to JSON null

use serde_json::Value;

use super::super::super::Support::DecodeResponse::Fn as DecodeResponse;

use super::super::Support::Response::Fn as Response;

#[test]
fn Fn() {
	assert_eq!(DecodeResponse(Response(1)), Ok(Value::Null));
}
