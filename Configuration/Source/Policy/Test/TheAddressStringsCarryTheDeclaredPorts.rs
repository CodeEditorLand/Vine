//! # Vine::Policy::Test::TheAddressStringsCarryTheDeclaredPorts: the default address strings carry the declared ports

use super::super::Endpoint::AirAddress;

use super::super::Endpoint::AirPort;

use super::super::Endpoint::CocoonAddress;

use super::super::Endpoint::CocoonPort;

use super::super::Endpoint::MountainAddress;

use super::super::Endpoint::MountainPort;

#[test]
fn Fn() {
	assert_eq!(
		MountainAddress::Const
			.parse::<std::net::SocketAddr>()
			.unwrap()
			.port(),
		MountainPort::Const
	);

	assert_eq!(
		CocoonAddress::Const
			.parse::<std::net::SocketAddr>()
			.unwrap()
			.port(),
		CocoonPort::Const
	);

	assert_eq!(
		AirAddress::Const.parse::<std::net::SocketAddr>().unwrap().port(),
		AirPort::Const
	);
}
