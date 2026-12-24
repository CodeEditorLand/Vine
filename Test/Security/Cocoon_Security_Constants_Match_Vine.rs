//! # Security::Cocoon_Security_Constants_Match_Vine

#[test]
fn Fn() {
	assert_eq!(Vine::Security::Env::AuthTokenEnv::Const, "VINE_AUTH_TOKEN");

	assert_eq!(Vine::Security::Env::AuthTokenMetadataKey::Const, "x-vine-auth-token");

	assert_eq!(Vine::Security::Env::EnableTLSEnv::Const, "MOUNTAIN_ENABLE_TLS");

	assert_eq!(Vine::Security::Env::TLSCaEnv::Const, "MOUNTAIN_TLS_CA");

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Cocoon = Root.join("..").join("Cocoon").join("Source");

	let TlsEnv_Text = std::fs::read_to_string(
		Cocoon.join("Configuration").join("Route").join("Value").join("TlsEnv.ts"),
	)
	.expect("read Cocoon Route/Value/TlsEnv.ts");

	let Relay_Token_Header = std::fs::read_to_string(
		Cocoon
			.join("Protocol")
			.join("Relay")
			.join("Value")
			.join("RelayTokenHeader.ts"),
	)
	.expect("read Cocoon Relay/Value/RelayTokenHeader.ts");

	let Relay_Create = std::fs::read_to_string(
		Cocoon
			.join("Protocol")
			.join("Relay")
			.join("Function")
			.join("Transport")
			.join("CreateRelay.ts"),
	)
	.expect("read Cocoon Relay/Function/Transport/CreateRelay.ts");

	let Relay_Connection = std::fs::read_to_string(
		Cocoon
			.join("Protocol")
			.join("Relay")
			.join("Function")
			.join("Address")
			.join("Connection.ts"),
	)
	.expect("read Cocoon Relay/Function/Address/Connection.ts");

	assert!(
		TlsEnv_Text.contains(&format!(
			"export default \"{}\"",
			Vine::Security::Env::EnableTLSEnv::Const
		)),
		"Cocoon TlsEnv must equal Vine EnableTLSEnv"
	);

	assert!(
		Relay_Token_Header.contains(&format!(
			"export default \"{}\"",
			Vine::Security::Env::AuthTokenMetadataKey::Const
		)),
		"Cocoon RelayTokenHeader must equal Vine AuthTokenMetadataKey"
	);

	assert!(
		Relay_Create.contains(&format!(
			"process.env[\"{}\"]",
			Vine::Security::Env::AuthTokenEnv::Const
		)),
		"Cocoon must read Vine AuthTokenEnv"
	);

	assert!(
		Relay_Connection.contains(&format!(
			"process.env[\"{}\"]",
			Vine::Security::Env::TLSCaEnv::Const
		)),
		"Cocoon must read Vine TLSCaEnv"
	);
}
