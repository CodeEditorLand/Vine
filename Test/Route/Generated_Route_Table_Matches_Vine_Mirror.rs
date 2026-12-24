//! # Route::Generated_Route_Table_Matches_Vine_Mirror: Water's generated route table

#[test]
fn Fn() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Path = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Water")
		.join("Route.rs");

	let Text = std::fs::read_to_string(&Path)
		.expect("read Mountain Generated/Water/Route.rs");

	let Blocks:Vec<&str> = Text
		.split("\n    Row {")
		.skip(1)
		.map(|Block| Block.split("},").next().unwrap_or(Block))
		.collect();

	let mut Routes = 0usize;

	let mut Combinations = 0usize;

	let mut Profiles = 0usize;

	let mut Overlays = 0usize;

	for Block in Blocks {
		let Kind = Field(Block, "Kind");

		let ID = Field(Block, "ID");

		let Preset = Field(Block, "Route");

		let Workbench = Field(Block, "Workbench");

		let ExtensionHost = Field(Block, "ExtensionHost");

		let Transport = Field(Block, "Transport");

		match Kind.as_str() {
			"Route" => {
				Routes += 1;

				assert_eq!(
					Policy_By_Name(&ID),
					Some(Expected_From_Dims(&Workbench, &ExtensionHost)),
					"generated route {ID}"
				);
			},

			"Combination" => {
				Combinations += 1;

				assert_eq!(
					Policy_Of(&Record {
						Route:"Combination".to_string(),

						Shell:Field(Block, "Shell"),

						Workbench:Workbench.clone(),

						ExtensionHost:ExtensionHost.clone(),

						Transport:Transport.clone(),

						Compile:Vec::new(),
					}),
					Expected_From_Dims(&Workbench, &ExtensionHost),
					"combination {ID}"
				);
			},

			"Profile" => {
				Profiles += 1;

				let Name = ID.strip_prefix("Profile/").unwrap_or(&ID);

				assert_eq!(
					PROFILES
						.iter()
						.find(|(Each, _)| *Each == Name)
						.map(|(_, Mapped)| *Mapped),
					Some(Preset.as_str()),
					"profile {Name}"
				);
			},

			"Overlay" => {
				Overlays += 1;

				let Name = ID.strip_prefix("Overlay/").unwrap_or(&ID);

				let Mapped = OVERLAYS
					.iter()
					.find(|(Each, _)| *Each == Name)
					.map(|(_, Preset)| *Preset);

				if Preset == "Unchanged" {
					assert_eq!(Mapped, Some(None), "tier-only overlay {Name}");
				} else {
					assert_eq!(
						Mapped,
						Some(Some(Preset.as_str())),
						"overlay {Name}"
					);
				}
			},

			Other => panic!("unexpected generated row kind {Other}"),
		}
	}

	assert_eq!(Routes, 4, "generated Route rows");

	assert_eq!(Combinations, 120, "generated valid combinations");

	assert_eq!(Profiles, 39, "generated Profile rows");

	assert_eq!(Overlays, 13, "generated Overlay rows");
}

use super::Expected_From_Dims::Fn as Expected_From_Dims;
use super::Field::Fn as Field;
use Vine::Route::{
	PolicyResolve::{
		Policy_By_Name::Fn as Policy_By_Name,
		Policy_Of::Fn as Policy_Of,
	},
	Record::Struct as Record,
	Table::{
		Overlays::Const as OVERLAYS,
		Profiles::Const as PROFILES,
	},
};
