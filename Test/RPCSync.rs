//! # Vine::Test::RPCSync: Mountain/Vine shared RPC handler rows stay in sync
//!
//! ## Contract
//!
//! - `Shared_RPC_Rows_Match_Mountain`: reads Vine's
//!   `Configuration/Generated/RPC.rs` and the sibling
//!   `../Mountain/Configuration/Generated/Surface/RPC.rs`, extracts the shared
//!   `DIGEST` (SHA-256 over the `|`-joined handler row cells) and `COUNT`
//!   constants from both, and asserts they are equal and non-empty.
//!
//! ## Limits
//!
//! - Reads the sibling Mountain generated file as text; it is not a build
//!   dependency of Vine.
//! - Checks the shared digest and count only: Maintain Codegen Protocol owns
//!   both files and writes them from the same row set and digest.
//! - Mountain's file also carries per-method and dispatch tables beyond the
//!   shared handler rows; those are not compared here.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

/// Extracts the quoted value of `pub const DIGEST: &str = "..."`.
fn Digest_Of(Text:&str) -> Option<String> {
	let Line = Text.lines().find(|Line| {
		Line.trim_start().starts_with("pub const DIGEST: &str = \"")
	})?;

	let Rest = Line.split_once('"')?.1;

	let End = Rest.find('"')?;

	Some(Rest[..End].to_string())
}

/// Extracts the numeric value of `pub const COUNT: usize = N`.
fn Count_Of(Text:&str) -> Option<usize> {
	let Line = Text.lines().find(|Line| {
		Line.trim_start().starts_with("pub const COUNT: usize = ")
	})?;

	let Rest = Line.trim_start().strip_prefix("pub const COUNT: usize = ")?;

	let Digits:String = Rest.chars().take_while(char::is_ascii_digit).collect();

	Digits.parse().ok()
}

#[test]
fn Shared_RPC_Rows_Match_Mountain() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let VinePath = Root.join("Configuration").join("Generated").join("RPC.rs");

	let MountainPath = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Generated")
		.join("Surface")
		.join("RPC.rs");

	let VineText =
		std::fs::read_to_string(&VinePath).expect("read Vine RPC.rs");

	let MountainText =
		std::fs::read_to_string(&MountainPath).expect("read Mountain RPC.rs");

	let Vine_Digest = Digest_Of(&VineText).expect("Vine DIGEST");

	let Mountain_Digest = Digest_Of(&MountainText).expect("Mountain DIGEST");

	let Vine_Count = Count_Of(&VineText).expect("Vine COUNT");

	assert!(!Vine_Digest.is_empty(), "empty digest");

	assert_eq!(Vine_Digest, Mountain_Digest, "shared handler row digest");

	assert_eq!(
		Vine_Count,
		Count_Of(&MountainText).expect("Mountain COUNT"),
		"shared handler row count"
	);

	assert_eq!(Vine_Count, 172, "shared ExtHostRPC handler rows");
}

use std::path::Path;
