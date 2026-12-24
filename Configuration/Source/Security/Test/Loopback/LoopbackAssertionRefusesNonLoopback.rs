//! # Vine::Security::Test::Loopback::LoopbackAssertionRefusesNonLoopback: loopback addresses pass the bind assertion; wildcard and LAN addresses are refused

use super::super::super::Loopback::AssertLoopback::Fn as AssertLoopback;

/// Loopback addresses (IPv4 and IPv6) pass the bind assertion; wildcard
/// and LAN addresses are refused.
#[test]
fn Fn() {
	assert!(
		AssertLoopback("127.0.0.1:50051".parse().unwrap(), "Test").is_ok()
	);

	assert!(AssertLoopback("[::1]:50051".parse().unwrap(), "Test").is_ok());

	assert!(
		AssertLoopback("0.0.0.0:50051".parse().unwrap(), "Test").is_err()
	);

	assert!(AssertLoopback("[::]:50051".parse().unwrap(), "Test").is_err());

	assert!(
		AssertLoopback("192.168.1.10:50051".parse().unwrap(), "Test")
			.is_err()
	);
}
