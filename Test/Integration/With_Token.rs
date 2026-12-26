//! # Integration::With_Token: wraps a request with the session token

/// Wraps `Message` in a request carrying the session token metadata.
pub(super) fn Fn<T>(Message:T) -> Request<T> {

	let mut Request_ = Request::new(Message);

	AttachToken(&mut Request_).expect("attach token");

	Request_
}

use tonic::Request;

use Vine::Security::Token::AttachToken::Fn as AttachToken;
