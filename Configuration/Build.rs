//! # Vine::Build: Vine build script
//!
//! ## What this is
//!
//! Compiles `Proto/Vine.proto` with `tonic_prost_build` into `OUT_DIR`:
//! `Vine.rs` (messages, clients and servers, included by `crate::Generated`)
//! and `VineDescriptor.bin` (the `FileDescriptorSet`, read by
//! `crate::Protocol`).
//!
//! ## What it refuses
//!
//! - Writing into the source tree (a build script owns `OUT_DIR` only; the
//!   tracked `Generated/vine.rs` is a pre-migration witness, no longer
//!   compiled); a build without a descriptor is a build failure.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Connective::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Directives.Watch("Proto/Vine.proto");
	Directives.Watch("Configuration/Build.rs");

	Directives.Emit()?;

	let OutDir = std::path::PathBuf::from(
		std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?,
	);

	tonic_prost_build::configure()
		.build_server(true)
		.build_client(true)
		.out_dir(&OutDir)
		.file_descriptor_set_path(OutDir.join("VineDescriptor.bin"))
		.compile_well_known_types(true)
		.compile_protos(&["Proto/Vine.proto"], &["Proto"])?;

	Ok(())
}
