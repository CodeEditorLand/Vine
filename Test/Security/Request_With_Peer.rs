//! # Security::Request_With_Peer: one request with a peer and optional token

/// One request with a `TcpConnectInfo` peer and an optional token.
pub(super) fn Fn(
	Peer: Option<std::net::SocketAddr>,

	Token: Option<&str>,
) -> Request<()> {
	let mut Request_ = Request::new(());

	Request_.extensions_mut().insert(
		tonic::transport::server::TcpConnectInfo {
			local_addr: Some("127.0.0.1:50051".parse().expect("local")),

			remote_addr: Peer,
		},
	);

	if let Some(Token) = Token {
		Request_
			.metadata_mut()
			.insert(AuthTokenMetadataKey, Token.parse().expect("ascii token"));
	}

	Request_
}

use tonic::Request;
use Vine::Security::Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey;
