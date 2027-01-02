//! # Route::Policies_Are_Self_Consistent: every route policy satisfies the rules

#[test]
fn Fn() {
	let Loopback: std::net::IpAddr = "127.0.0.1".parse().unwrap();

	let Non_Loopback: std::net::IpAddr = "10.0.0.5".parse().unwrap();

	for (Name, Policy) in ROUTES {
		assert!(Policy.RequireToken, "{Name}: token required");

		let Is_Remote = Policy.Transport == Transport::Remote;

		assert_eq!(Is_Remote, Policy.TLS == TLS::Required, "{Name}: TLS rule");

		assert_eq!(Is_Remote, !Policy.LoopbackOnly, "{Name}: loopback rule");

		if !Is_Remote {
			assert_eq!(Policy.TLS, TLS::Optional, "{Name}: optional TLS");
		}

		assert!(Allows_Bind(Policy, Loopback), "{Name}: loopback bind");

		assert_eq!(
			Allows_Bind(Policy, Non_Loopback),
			Is_Remote,
			"{Name}: non-loopback bind"
		);

		assert_eq!(
			Allows_Peer(Policy, Non_Loopback),
			Is_Remote,
			"{Name}: non-loopback peer"
		);
	}
}

use Vine::Route::{
	Security::Guard::{Allows_Bind::Fn as Allows_Bind, Allows_Peer::Fn as Allows_Peer},
	Security::TLS::RouteTLS as TLS,
	Environment::Table::Routes::Const as ROUTES,
	Security::Transport::RouteTransport as Transport,
};
