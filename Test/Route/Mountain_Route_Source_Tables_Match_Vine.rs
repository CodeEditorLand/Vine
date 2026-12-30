//! # Route::Mountain_Route_Source_Tables_Match_Vine: authored Common route tables match Vine

#[test]
fn Fn() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Table = Root
		.join("..")
		.join("Common")
		.join("Configuration")
		.join("Source")
		.join("Domain")
		.join("Route");

	let Profiles_Text = std::fs::read_to_string(Table.join("Profiles.rs"))
		.expect("read Common Domain/Route/Profiles.rs");

	let Overlays_Text = std::fs::read_to_string(Table.join("Overlays.rs"))
		.expect("read Common Domain/Route/Overlays.rs");

	let Presets_Text = std::fs::read_to_string(Table.join("Presets.rs"))
		.expect("read Common Domain/Route/Presets.rs");

	// PROFILES: ("profile", "Preset")
	let mut Mountain_Profiles:Vec<(String, String)> =
		Section(&Profiles_Text, "Const")
			.lines()
			.filter(|Line| Line.contains("(\""))
			.filter_map(|Line| {
				let Values = Quotes(Line);

				(Values.len() == 2)
					.then(|| (Values[0].clone(), Values[1].clone()))
			})
			.collect();

	Mountain_Profiles.sort();

	let mut Vine_Profiles:Vec<(String, String)> = PROFILES
		.iter()
		.map(|(Profile, Preset)| (Profile.to_string(), Preset.to_string()))
		.collect();

	Vine_Profiles.sort();

	assert_eq!(Mountain_Profiles.len(), 39);

	assert_eq!(Vine_Profiles, Mountain_Profiles, "profile mappings");

	// OVERLAYS: ("Overlay", Some("Preset") | None)
	let mut Mountain_Overlays:Vec<(String, Option<String>)> =
		Section(&Overlays_Text, "Const")
			.lines()
			.filter(|Line| Line.contains("(\""))
			.filter_map(|Line| {
				let Values = Quotes(Line);

				if Values.is_empty() {
					return None;
				}

				let Preset = if Line.contains("Some(") && Values.len() >= 2 {
					Some(Values[1].clone())
				} else {
					None
				};

				Some((Values[0].clone(), Preset))
			})
			.collect();

	Mountain_Overlays.sort();

	let mut Vine_Overlays:Vec<(String, Option<String>)> = OVERLAYS
		.iter()
		.map(|(Overlay, Preset)| {
			(Overlay.to_string(), Preset.map(str::to_string))
		})
		.collect();

	Vine_Overlays.sort();

	assert_eq!(Mountain_Overlays.len(), 13);

	assert_eq!(Vine_Overlays, Mountain_Overlays, "overlay mappings");

	// PRESETS: (Name, Shell, Workbench, ExtensionHost, Transport, Compile)
	let Preset_Section = Section(&Presets_Text, "Const");

	let mut Presets = 0usize;

	for Chunk in Preset_Section.split("),") {
		let Values = Quotes(Chunk);

		if Values.len() != 6 {
			continue;
		}

		let Name = &Values[0];

		assert_eq!(
			Policy_By_Name(Name),
			Some(Expected_From_Dims((&Values[2]), (&Values[3]))),
			"preset {Name}"
		);

		Presets += 1;
	}

	assert_eq!(Presets, 23, "authored presets");

	assert_eq!(ROUTES.len(), 80, "Vine ROUTES rows");
}

use Vine::Route::{
	PolicyResolve::Policy_By_Name::Fn as Policy_By_Name,
	Table::{
		Overlays::Const as OVERLAYS,
		Profiles::Const as PROFILES,
		Routes::Const as ROUTES,
	},
};

use super::{
	Expected_From_Dims::Fn as Expected_From_Dims,
	Quotes::Fn as Quotes,
	Section::Fn as Section,
};
