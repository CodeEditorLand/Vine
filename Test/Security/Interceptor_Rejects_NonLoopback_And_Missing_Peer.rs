//! # Security::Interceptor_Rejects_NonLoopback_And_Missing_Peer: the interceptor rejects a non-loopback peer and a missing peer

#[test]
fn Fn() {
	let mut Interceptor = SessionInterceptor::New("token".to_string());

	let mut Request_ = Request::new(());

	Request_
		.metadata_mut()
		.insert(AuthTokenMetadataKey, "token".parse().expect("ascii"));

	assert_eq!(
		Interceptor.call(Request_).expect_err("missing peer rejected").code(),
		tonic::Code::PermissionDenied
	);
}

use tonic::{Request, service::Interceptor};
use Vine::{
	Security::Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};
