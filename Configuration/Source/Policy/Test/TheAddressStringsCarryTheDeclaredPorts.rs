//! # Vine::Policy::Test::TheAddressStringsCarryTheDeclaredPorts: the default address strings carry the declared ports

#[test]
fn Fn() {

	assert_eq!(
		MountainAddress::Const.parse::<std::net::SocketAddr>().unwrap().port(),

		MountainPort::Const
	);

	assert_eq!(
		CocoonAddress::Const.parse::<std::net::SocketAddr>().unwrap().port(),

		CocoonPort::Const
	);

	assert_eq!(
		AirAddress::Const.parse::<std::net::SocketAddr>().unwrap().port(),

		AirPort::Const
	);
}

use super::super::Endpoint::{
	AirAddress,
	AirPort,
	CocoonAddress,
	CocoonPort,
	MountainAddress,
	MountainPort,
};
