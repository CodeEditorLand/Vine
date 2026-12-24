//! # Vine::Policy::Test::EveryDefaultAddressIsLoopback: every default address is a loopback address

#[test]
fn Fn() {
	for Address in [
		MountainAddress::Const,
		CocoonAddress::Const,
		AirAddress::Const,
	] {
		assert!(
			Address
				.parse::<std::net::SocketAddr>()
				.unwrap()
				.ip()
				.is_loopback(),
			"{} is not loopback",
			Address
		);
	}
}

use super::super::Endpoint::AirAddress;

use super::super::Endpoint::CocoonAddress;

use super::super::Endpoint::MountainAddress;
