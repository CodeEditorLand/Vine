//! # Route::Headless_And_Multi_Routes_Stay_Loopback: headless/multi routes stay loopback

#[test]
fn Fn() {
	for Name in [
		"R33",
		"R35",
		"R36",
		"R37",
		"Headless",
		"MultiWindow",
		"MultiWorkspace",
		"MultiHost",
	] {
		let Policy = Policy_By_Name(Name).unwrap_or_else(|| panic!("{Name}"));

		assert_eq!(Policy.Transport, Transport::Loopback, "{Name}");

		assert!(Policy.RequireToken, "{Name}");

		assert!(Policy.LoopbackOnly, "{Name}");

		assert_eq!(Policy.TLS, TLS::Optional, "{Name}");
	}
}

use Vine::Route::{
	Security::PolicyResolve::Policy_By_Name::Fn as Policy_By_Name,
	Security::TLS::RouteTLS as TLS,
	Security::Transport::RouteTransport as Transport,
};
