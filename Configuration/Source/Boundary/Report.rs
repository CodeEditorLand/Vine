//! # Vine::Boundary::Report: build the boundary report
//!
//! ## Contract
//!
//! - `Fn(VineRoot, WaterDir) -> Result<Summary::Struct, String>`: scans the
//!   Vine tree and the Water switch ledger into the boundary report.
//!
//! ## Limits
//!
//! - Text scans and typed emit-state rows only; it does not resolve or author
//!   rows.

/// Builds the boundary report for `VineRoot` against `WaterDir`.
///
/// # Errors
///
/// Returns an error when `Cargo.toml`, `README.md`, the typed emit state,
/// `RouteState.json` or a scanned source file is unreadable, or the emit state
/// or switch ledger is malformed.
pub fn Fn(VineRoot:&Path, WaterDir:&Path) -> Result<Struct, String> {
	let Configuration = VineRoot.join("Configuration");

	let mut Summary = Struct::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	for Dir in ["Source", "Override", "Generated"] {
		Rust_Files::Fn(&Configuration.join(Dir), &mut Files);
	}

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Rust_Files::Fn(&VineRoot.join("Proto"), &mut Files);

	Files.sort();

	let Own =
		std::fs::canonicalize(Configuration.join("Source").join("Boundary.rs"))
			.ok();

	for Path in Files.iter() {
		if std::fs::canonicalize(Path)
			.ok()
			.is_some_and(|Item| Some(&Item) == Own.as_ref())
		{
			continue;
		}

		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		for (Line, Token) in Scan_Text::Fn(&Text) {
			Summary.Forbidden_Refs.push(format!(
				"{}:{}: {}",
				Path.strip_prefix(VineRoot)
					.unwrap_or(Path)
					.display()
					.to_string(),
				Line,
				Token
			));
		}

		if Path
			.strip_prefix(&Configuration)
			.ok()
			.and_then(|Rest| Rest.to_str())
			.is_some_and(|Rest| Rest.starts_with("Source"))
		{
			let Relative = Path
				.strip_prefix(VineRoot)
				.unwrap_or(Path)
				.display()
				.to_string();

			for (Line, Text) in Facades_Of::Fn(&Text) {
				Summary
					.Facades
					.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}
	}

	let mut Research:Vec<String> = Vec::new();

	for Dir in [Configuration.clone(), VineRoot.join("Source")] {
		Named_Files::Fn(&Dir, &["Keys.json", "Keys.rs"], &mut Research);
	}

	Research.sort();

	Summary.Research_Files = Research;

	Summary.Research_Deps = Deps_Of::Fn(
		&V!((std::fs::read_to_string(VineRoot.join("Cargo.toml"))) |> Context("boundary: Cargo.toml"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	let Generated = Configuration.join("Generated");

	let Land_Root = VineRoot
		.parent()
		.and_then(|Parent| Parent.parent())
		.unwrap_or_else(|| Path::new(""));

	let Store_Path =
		Land_Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Tree = Spatial::Path::Relative_Or::Fn(Land_Root, &Generated);

	Summary.Generated_Manifest =
		Manifest_Files::Fn(&Store_Path, &Tree)?;

	let Listed:BBTreeSet<String> =
		Summary.Generated_Manifest.iter().cloned().collect();

	let mut On_Disk:BBTreeSet<String> = BBTreeSet::new();

	if let Ok(Entries) = std::fs::read_dir(&Generated) {
		for Entry in Entries.flatten() {
			let Path = Entry.path();

			let Some(Name) = Path
				.file_name()
				.and_then(|Item| Item.to_str())
				.map(str::to_string)
			else {
				continue;
			};

			if Name.starts_with('.') || !Path.is_file() {
				continue;
			}

			On_Disk.insert(Name.clone());

			if !Marked_Generated::Fn(&std::fs::read_to_string(&Path).map_err(
				|Error| format!("boundary: {}: {Error}", Path.display()),
			)?) {
				Summary.Generated_Unmarked.push(Name);
			}
		}
	}

	for Name in &Summary.Generated_Manifest {
		if !On_Disk.contains(Name) {
			Summary.Generated_Missing.push(Name.clone());
		}
	}

	for Name in &On_Disk {
		if !Listed.contains(Name) {
			Summary.Generated_Untracked.push(Name.clone());
		}
	}

	let Readme = V!((std::fs::read_to_string(VineRoot.join("README.md"))) |> Context("boundary: README.md"))?;

	Summary.Plane_Declared =
		Readme.contains("Product plane") && Readme.contains("owner `Vine`");

	let RPCPath = Generated.join("RPC.rs");

	let RPCText = std::fs::read_to_string(&RPCPath)
		.map_err(|Error| format!("boundary: {}: {Error}", RPCPath.display()))?;

	let Rows = Row_Surfaces::Fn(&RPCText);

	Summary.Generated_Rows = Rows.len();

	let mut Product_Tiles:BBTreeSet<String> = BBTreeSet::new();

	let mut Classified:BBTreeSet<String> = BBTreeSet::new();

	let RouteState_Path = WaterDir.join("RouteState.json");

	if RouteState_Path.is_file() {
		let Text =
			std::fs::read_to_string(&RouteState_Path).map_err(|Error| {
				format!("boundary: {}: {Error}", RouteState_Path.display())
			})?;

		let Value:serde_json::Value =
			serde_json::from_str(&Text).map_err(|Error| {
				format!("boundary: {}: {Error}", RouteState_Path.display())
			})?;

		match V!(Value |> Key("schema") |> Texted) {
			Some("RouteState/0.0.1") => {},

			Other => {
				return Err(format!(
					"boundary: {}: unsupported schema {:?}",
					RouteState_Path.display(),
					Other
				));
			},
		}

		for (Key, Set) in [
			("ProductTile", &mut Product_Tiles),
			("Classified", &mut Classified),
		] {
			if let Some(Items) = Value
				.pointer(&format!("/states/{}", Key))
				.and_then(serde_json::Value::as_array)
			{
				for Item in Items {
					if let Some(Name) = Item.as_str() {
						Set.insert(Name.to_string());
					}
				}
			}
		}
	}

	Summary.Switch_ProductTiles = Product_Tiles.len();

	Summary.Unpromoted_Rows = Rows
		.iter()
		.filter(|Surface| {
			!Product_Tiles.contains(*Surface) && !Classified.contains(*Surface)
		})
		.cloned()
		.collect();

	let Emitted:BBTreeSet<&str> = Rows.iter().map(String::as_str).collect();

	Summary.Unemitted_ProductTiles = Product_Tiles
		.iter()
		.filter(|Surface| Surface.starts_with("ExtHostRPC/"))
		.filter(|Surface| !Emitted.contains(Surface.as_str()))
		.cloned()
		.collect();

	let ProtoPath = Generated.join("Water.proto");

	let ProtoText = std::fs::read_to_string(&ProtoPath).map_err(|Error| {
		format!("boundary: {}: {Error}", ProtoPath.display())
	})?;

	let RPCs = Proto_RPCs::Fn(&ProtoText);

	Summary.Proto_RPCs = RPCs.len();

	let Shapes:BBTreeSet<&str> = Rows
		.iter()
		.map(|Surface| {
			Surface.strip_prefix("ExtHostRPC/").unwrap_or(Surface.as_str())
		})
		.collect();

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	for Name in RPCs.iter() {
		let Name = Name.as_str();

		if !Seen.insert(Name) {
			Summary.Proto_Mismatches.push(format!("duplicate rpc {}", Name));

			continue;
		}

		if !Shapes.contains(Name.split("__").next().unwrap_or(Name)) {
			Summary.Proto_Mismatches.push(format!("unexpected rpc {}", Name));
		}
	}

	for Shape in Shapes.iter() {
		if !Seen.contains(*Shape) {
			Summary.Proto_Mismatches.push(format!("missing rpc {}", Shape));
		}
	}

	Summary.Proto_Mismatches.sort();

	Ok(Summary)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use super::{
	Inspect::{
		Manifest_Files,
		Marked_Generated,
		Named_Files,
		Proto_RPCs,
		Row_Surfaces,
		Rust_Files,
	},
	Rule::{Deps_Of, Facades_Of, Scan_Text},
	Summary::Struct,
};
