//! # Route::R19_And_R23_Are_Disabled_Static_Routes: R19/R23 stay disabled

#[test]
fn Fn() {
	let Loopback: std::net::IpAddr = "127.0.0.1".parse().unwrap();

	let Non_Loopback: std::net::IpAddr = "0.0.0.0".parse().unwrap();

	for (Name, Workbench, ExtensionHost) in
		[("R19", "Static", "None"), ("R23", "Bundled", "WebWorker")]
	{
		let Policy = Policy_By_Name(Name)
			.unwrap_or_else(|| panic!("{Name} must be in ROUTES"));

		assert_eq!(Policy.Transport, Transport::Disabled, "{Name} transport");

		assert!(Policy.RequireToken, "{Name} token");

		assert_eq!(Policy.TLS, TLS::Optional, "{Name} tls");

		assert!(Policy.LoopbackOnly, "{Name} loopback only");

		assert_eq!(Policy, Disabled_Policy, "{Name} policy");

		assert!(
			Expected_From_Dims(Workbench, ExtensionHost) == Disabled_Policy,
			"{Name} dims rule"
		);

		assert!(Allows_Bind(&Policy, Loopback), "{Name} loopback bind");

		assert!(
			!Allows_Bind(&Policy, Non_Loopback),
			"{Name} non-loopback bind"
		);

		assert!(Allows_Peer(&Policy, Loopback), "{Name} loopback peer");

		assert!(
			!Allows_Peer(&Policy, Non_Loopback),
			"{Name} non-loopback peer"
		);

		assert!(Require_TLS(&Policy).is_ok(), "{Name} tls optional");
	}

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Wind")
		.join("Source")
		.join("Configuration")
		.join("RouteCatalog")
		.join("Value")
		.join("RouteCatalog.ts");

	let Text = std::fs::read_to_string(&Path)
		.expect("read Wind RouteCatalog/Value/RouteCatalog.ts");

	for (Name, Expected) in [
		(
			"R19",
			&[
				"ExtensionHost: \"None\"",
				"Compile: [\"Static\"]",
				"Workbench: \"Static\"",
			][..],
		),
		(
			"R23",
			&[
				"ExtensionHost: \"WebWorker\"",
				"Compile: [\"Static\", \"ExtensionHostWorker\"]",
				"Workbench: \"Bundled\"",
				"Transport: \"WebSocketDirect\"",
			][..],
		),
	] {
		let Start = Text
			.find(&format!("CreateRouteRow(\"RouteCatalog:{Name}\""))
			.unwrap_or_else(|| panic!("Wind catalog has {Name}"));

		let Block = &Text[Start..];

		let End = Block.find('\n').unwrap_or(Block.len());

		let Block = &Block[..End];

		for Needle in Expected {
			assert!(
				Block.contains(Needle),
				"{Name} catalog must keep `{Needle}`"
			);
		}
	}
}

use Vine::Route::{
	Security::Guard::{
		Allows_Bind::Fn as Allows_Bind,
		Allows_Peer::Fn as Allows_Peer,
		Require_TLS::Fn as Require_TLS,
	},
	Security::Policy::{DisabledPolicy::Const as Disabled_Policy, RoutePolicy as Policy},
	Security::PolicyResolve::Policy_By_Name::Fn as Policy_By_Name,
	Security::TLS::RouteTLS as TLS,
	Security::Transport::RouteTransport as Transport,
};

use super::Expected_From_Dims::Fn as Expected_From_Dims;
