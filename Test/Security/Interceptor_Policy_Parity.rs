//! # Security::Interceptor_Policy_Parity: the interceptor's allow and deny decisions match the route policy for loopback and remote peers

#[test]
fn Fn() {
	let Session = SessionToken();

	let Loopback_Peer: Option<std::net::SocketAddr> =
		Some("127.0.0.1:55000".parse().expect("loopback peer"));

	let Remote_Peer: Option<std::net::SocketAddr> =
		Some("10.0.0.5:55000".parse().expect("remote peer"));

	// Every transport policy requires the token on loopback, refuses a
	// non-loopback peer unless it is Remote, and fails closed without a peer.
	for (Name, Policy) in [
		("Disabled", &Disabled_Policy),
		("Loopback", &Loopback_Policy),
		("Bridge", &Bridge_Policy),
		("Remote", &Remote_Policy),
	] {
		let Is_Remote = std::ptr::eq(Policy, &Remote_Policy);

		let mut Guard = SessionInterceptor::FromPolicy(Policy);

		assert!(
			Guard.call(Request_With_Peer(Loopback_Peer, Some(Session))).is_ok(),
			"{Name}: loopback + token"
		);

		assert_eq!(
			Guard
				.call(Request_With_Peer(Loopback_Peer, None))
				.expect_err("missing token")
				.code(),
			tonic::Code::Unauthenticated,
			"{Name}: loopback missing token"
		);

		assert_eq!(
			Guard
				.call(Request_With_Peer(Loopback_Peer, Some("wrong-token")))
				.expect_err("wrong token")
				.code(),
			tonic::Code::Unauthenticated,
			"{Name}: loopback wrong token"
		);

		let Remote_Result =
			Guard.call(Request_With_Peer(Remote_Peer, Some(Session)));

		if Is_Remote {
			assert!(Remote_Result.is_ok(), "{Name}: remote peer + token");
		} else {
			assert_eq!(
				Remote_Result
					.expect_err("non-remote policy refuses remote peer")
					.code(),
				tonic::Code::PermissionDenied,
				"{Name}: remote peer + token"
			);
		}

		assert_eq!(
			Guard
				.call(Request_With_Peer(Remote_Peer, None))
				.expect_err("remote peer no token")
				.code(),
			if Is_Remote {
				tonic::Code::Unauthenticated
			} else {
				tonic::Code::PermissionDenied
			},
			"{Name}: remote peer no token"
		);

		assert_eq!(
			Guard
				.call(Request_With_Peer(None, Some(Session)))
				.expect_err("missing peer")
				.code(),
			tonic::Code::PermissionDenied,
			"{Name}: missing peer"
		);
	}
}

use tonic::service::Interceptor;
use Vine::{
	Route::Security::Policy::{
		BridgePolicy::Const as Bridge_Policy,
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
	},
	Security::Token::SessionToken::Fn as SessionToken,
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::Request_With_Peer::Fn as Request_With_Peer;
