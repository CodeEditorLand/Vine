//! # Route::Allows_Bind_And_Peer_Follow_Policy: bind/peer guards follow policy

#[test]
fn Fn() {
	assert!(Allows_Bind(&Loopback_Policy, "127.0.0.1".parse().unwrap()));

	assert!(Allows_Bind(&Loopback_Policy, "::1".parse().unwrap()));

	assert!(!Allows_Bind(&Loopback_Policy, "0.0.0.0".parse().unwrap()));

	assert!(!Allows_Bind(&Loopback_Policy, "10.0.0.5".parse().unwrap()));

	assert!(!Allows_Peer(&Loopback_Policy, "10.0.0.5".parse().unwrap()));

	assert!(Allows_Bind(&Remote_Policy, "127.0.0.1".parse().unwrap()));

	assert!(Allows_Bind(&Remote_Policy, "10.0.0.5".parse().unwrap()));

	assert!(Allows_Peer(&Remote_Policy, "10.0.0.5".parse().unwrap()));

	assert!(Allows_Bind(&Bridge_Policy, "127.0.0.1".parse().unwrap()));

	assert!(!Allows_Bind(&Bridge_Policy, "10.0.0.5".parse().unwrap()));
}

use Vine::Route::{
	Security::Guard::{Allows_Bind::Fn as Allows_Bind, Allows_Peer::Fn as Allows_Peer},
	Security::Policy::{
		BridgePolicy::Const as Bridge_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
	},
};
