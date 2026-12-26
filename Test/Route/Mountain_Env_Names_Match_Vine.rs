//! # Route::Mountain_Env_Names_Match_Vine: Mountain's route env names

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Source")
		.join("Route")
		.join("Resolution")
		.join("From_Env.rs");

	let Text = std::fs::read_to_string(&Path)
		.expect("read Mountain Route/Resolution/From_Env.rs");

	let Block = Text
		.split("for Key in [")
		.nth(1)
		.and_then(|Rest| Rest.split("] {").next())
		.expect("From_Env key list");

	let mut Mountain:Vec<String> = Vec::new();

	let mut Rest = Block;

	while let Some((_, After)) = Rest.split_once('"') {
		let Some((Value, Tail)) = After.split_once('"') else {
			break;
		};

		Mountain.push(Value.to_string());

		Rest = Tail;
	}

	Mountain.sort();

	Mountain.dedup();

	let mut Vine:Vec<String> = [
		EnvRoute,

		EnvProfile,

		EnvShell,

		EnvWorkbench,

		EnvExtensionHost,

		EnvTransport,

		EnvCompile,
	]
	.iter()
	.map(|Name| Name.to_string())
	.collect();

	Vine.sort();

	assert_eq!(Mountain, Vine, "Mountain/Vine route env names");
}

use Vine::Route::Env::{
	EnvCompile::Const as EnvCompile,
	EnvExtensionHost::Const as EnvExtensionHost,
	EnvProfile::Const as EnvProfile,
	EnvRoute::Const as EnvRoute,
	EnvShell::Const as EnvShell,
	EnvTransport::Const as EnvTransport,
	EnvWorkbench::Const as EnvWorkbench,
};
