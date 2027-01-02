//! # Vine::Boundary::Report: build the boundary report
//!
//! ## Contract
//!
//! - `Fn(VineRoot) -> Result<Summary::BoundarySummaryRow, String>`: scans the
//!   Vine tree into the boundary report.
//! - Excludes the Boundary implementation (`Configuration/Source/Boundary.rs`
//!   and the `Configuration/Source/Boundary` subtree) from the forbidden-token
//!   and cross-plane facade scan, skips product-owned
//!   `Common::Boundary::Rule::TokenAllowed` and `FacadeAllowed` sites, and
//!   collects `Keys`/`Research` files through
//!   `Common::Boundary::Files::Research_Files::Fn`.
//!
//! ## Limits
//!
//! - Text scans and generated-tree markers only; it does not resolve or author
//!   rows.

/// Builds the boundary report for `VineRoot`.
///
/// # Errors
///
/// Returns an error when `Cargo.toml`, `README.md`, the generated `RPC.rs` or
/// `Protocol.proto`, or a scanned source file is unreadable.
pub fn Fn(VineRoot: &Path) -> Result<SummaryRow, String> {
	let Configuration = VineRoot.join("Configuration");

	let mut Body = BoundarySummaryBody::default();

	let mut Files: Vec<PathBuf> = Vec::new();

	for Dir in ["Source", "Override", "Generated"] {
		Rust_Files::Fn(&Configuration.join(Dir), &mut Files);
	}

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Rust_Files::Fn(&VineRoot.join("Proto"), &mut Files);

	Files.sort();

	let Own_Directory = Hosted::File::Reads::Canonical::Resolve(
		&Configuration.join("Source").join("Boundary"),
	)
	.ok();

	let Own = Hosted::File::Reads::Canonical::Resolve(
		&Configuration.join("Source").join("Boundary.rs"),
	)
	.ok();

	for Path in Files.iter() {
		if Hosted::File::Reads::Canonical::Resolve(Path).ok().is_some_and(|Item| {
			Some(&Item) == Own.as_ref()
				|| Own_Directory
					.as_ref()
					.is_some_and(|Directory| Item.starts_with(Directory))
		}) {
			continue;
		}

		let Text = Hosted::File::Reads::Read::IO(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Body.Files_Scanned += 1;

		let Relative = Spatial::Path::Slash::Fn(
			&Path
				.strip_prefix(VineRoot)
				.unwrap_or(Path)
				.to_string_lossy(),
		);

		for (Line, Token) in Scan_Text::Fn(&Text) {
			if Common::Boundary::Rule::TokenAllowed::Fn(&Relative, Token) {
				continue;
			}

			Body.Forbidden_Refs
				.push(format!("{}:{}: {}", Relative, Line, Token));
		}

		if Path
			.strip_prefix(&Configuration)
			.ok()
			.and_then(|Rest| Rest.to_str())
			.is_some_and(|Rest| Rest.starts_with("Source"))
		{
			for (Line, Text) in Facades_Of::Fn(&Text) {
				if let Some(Root) =
					Common::Boundary::Rule::FacadeRoot::Fn(&Text)
				{
					if Common::Boundary::Rule::FacadeAllowed::Fn(
						&Relative, &Root,
					) {
						continue;
					}
				}

				Body.Facades.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}
	}

	let mut Research: Vec<String> = Vec::new();

	Common::Boundary::Files::Research_Files::Fn(VineRoot, &mut Research);

	Research.sort();

	Body.Research_Files = Research;

	Body.Research_Deps = Deps_Of::Fn(
		&V!((Hosted::File::Reads::Read::IO(&VineRoot.join("Cargo.toml"))) |> Context("boundary: Cargo.toml"))?,
	);

	for Name in ["Classification.json", "RouteState.json"] {
		if Configuration.join(Name).is_file() {
			Body.Local_Ledgers.push(Name.to_string());
		}
	}

	let Generated = Configuration.join("Generated");

	let mut On_Disk: BBTreeSet<String> = BBTreeSet::new();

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

			if !Marked_Generated::Fn(&Hosted::File::Reads::Read::IO(&Path).map_err(
				|Error| format!("boundary: {}: {Error}", Path.display()),
			)?) {
				Body.Generated_Unmarked.push(Name.clone());
			}

			On_Disk.insert(Name);
		}
	}

	Body.Generated_Files = On_Disk.into_iter().collect();

	let Readme = V!((Hosted::File::Reads::Read::IO(&VineRoot.join("README.md"))) |> Context("boundary: README.md"))?;

	Body.Plane_Declared = Readme.contains("Product plane")
		&& (Readme.contains("owner `Vine`")
			|| Readme.contains("owner [`Vine`]"));

	let RPCPath = Generated.join("RPC.rs");

	let RPCText = Hosted::File::Reads::Read::IO(&RPCPath)
		.map_err(|Error| format!("boundary: {}: {Error}", RPCPath.display()))?;

	let Rows = Row_Surfaces::Fn(&RPCText);

	Body.Generated_Rows = Rows.len();

	let ProtoPath = Generated.join("Protocol.proto");

	let ProtoText = Hosted::File::Reads::Read::IO(&ProtoPath).map_err(|Error| {
		format!("boundary: {}: {Error}", ProtoPath.display())
	})?;

	let RPCs = Proto_RPCs::Fn(&ProtoText);

	Body.Proto_RPCs = RPCs.len();

	let Shapes: BBTreeSet<&str> = Rows
		.iter()
		.map(|Surface| {
			Surface.strip_prefix("ExtHostRPC/").unwrap_or(Surface.as_str())
		})
		.collect();

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Name in RPCs.iter() {
		let Name = Name.as_str();

		if !Seen.insert(Name) {
			Body.Proto_Mismatches.push(format!("duplicate rpc {}", Name));

			continue;
		}

		if !Shapes.contains(Name.split("__").next().unwrap_or(Name)) {
			Body.Proto_Mismatches.push(format!("unexpected rpc {}", Name));
		}
	}

	for Shape in Shapes.iter() {
		if !Seen.contains(*Shape) {
			Body.Proto_Mismatches.push(format!("missing rpc {}", Shape));
		}
	}

	Body.Proto_Mismatches.sort();

	let mut Row =
		SummaryRow::From_Body(String::from("Vine.BoundarySummary"), Body);

	Row.Status = Common::Notice::NoticeStatus::Enum::Reachable;

	Row.Measure = Common::Notice::ContainerMeasure {
		Count: Common::Notice::ContainerCount::New(
			Row.Body.Files_Scanned as u64,
		),

		Weight: Common::Notice::ContainerWeight::New(
			Row.Body.Generated_Rows as u64,
		),
		..Common::Notice::ContainerMeasure::default()
	};

	Ok(Row)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use super::{
	Inspect::{Marked_Generated, Proto_RPCs, Row_Surfaces, Rust_Files},
	Rule::{Deps_Of, Facades_Of, Scan_Text},
	Summary::{BoundarySummaryBody, BoundarySummaryRow as SummaryRow},
};
