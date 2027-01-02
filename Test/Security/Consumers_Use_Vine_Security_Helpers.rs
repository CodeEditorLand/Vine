//! # Security::Consumers_Use_Vine_Security_Helpers: consumers use vine security helpers

#[test]
fn Fn() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Mountain = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Source")
		.join("Vine")
		.join("Server")
		.join("Initialize.rs");

	for (Name, Path) in [
		("Mountain", Mountain),
		(
			"Air",
			Root.join("..")
				.join("Air")
				.join("Configuration")
				.join("Source")
				.join("Binary")
				.join("Support")
				.join("Daemon")
				.join("RunDaemon.rs"),
		),
	] {
		let Text = std::fs::read_to_string(&Path)
			.unwrap_or_else(|Error| panic!("read {Name}: {Error}"));

		assert!(
			Text.contains(
				"Server::Security::SessionInterceptor::SecuritySessionInterceptor::FromPolicy"
			),

			"{Name} must use Vine SessionInterceptor::SecuritySessionInterceptor::FromPolicy"
		);

		assert!(
			Text.contains("Security::TLS::ServerTLSFromEnv::Fn"),
			"{Name} must use Vine Security::TLS::ServerTLSFromEnv::Fn"
		);

		assert!(
			Text.contains("InterceptedService::new")
				|| Text.contains("with_interceptor"),
			"{Name} must wrap services with the Vine interceptor"
		);

		assert!(
			!Text.contains(&format!(
				"\"{}\"",
				Vine::Security::Env::AuthTokenMetadataKey::Const
			)),
			"{Name} must not hand-roll the auth token header"
		);
	}
}
