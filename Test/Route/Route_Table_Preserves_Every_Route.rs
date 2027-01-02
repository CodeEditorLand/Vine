//! # Route::Route_Table_Preserves_Every_Route: every route row is preserved

#[test]
fn Fn() {
	for Index in 1..=50 {
		let Name = format!("R{Index}");

		assert!(Policy_By_Name(&Name).is_some(), "missing route {Name}");
	}

	for Name in ["R24-NodeBridge", "R24-RustParent"] {
		assert!(Policy_By_Name(Name).is_some(), "missing route {Name}");
	}

	assert_eq!(ROUTES.len(), 87, "52 numbered/variant + 35 named rows");

	assert_eq!(
		COMMON_ROUTES.len(),
		52,
		"50 numbered routes + two R24 variants"
	);

	for (Index, Row) in COMMON_ROUTES.iter().enumerate() {
		assert_eq!(ROUTES[Index].0, Row.ID, "route row {Index} order");
	}

	for Name in [
		"Server",
		"Static",
		"Sidecar",
		"IPC",
		"Remote",
		"NodeBridge",
		"RustParent",
		"Headless",
		"MultiWindow",
		"MultiWorkspace",
		"MultiHost",
		"Embedded",
		"Minimal",
		"Portable",
		"Offline",
		"HotReload",
		"Smoke",
		"Worker",
		"WebWorker",
		"GroveWASM",
		"InProcess",
	] {
		assert!(Policy_By_Name(Name).is_some(), "missing profile {Name}");
	}

	let mut Seen: Vec<&str> = ROUTES.iter().map(|(Name, _)| *Name).collect();

	let Total = Seen.len();

	Seen.sort();

	Seen.dedup();

	assert_eq!(Seen.len(), Total, "duplicate route rows");

	for Mode in [
		Transport::Disabled,
		Transport::Loopback,
		Transport::Bridge,
		Transport::Remote,
	] {
		assert!(
			ROUTES.iter().any(|(_, Policy)| Policy.Transport == Mode),
			"no row for {Mode:?}"
		);
	}
}

use Common::Domain::Route::Routes::Const::Const as COMMON_ROUTES;

use Vine::Route::{
	Security::PolicyResolve::Policy_By_Name::Fn as Policy_By_Name,
	Environment::Table::Routes::Const as ROUTES,
	Security::Transport::RouteTransport as Transport,
};
