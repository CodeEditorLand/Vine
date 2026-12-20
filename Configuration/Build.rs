//! # Vine::Build: Vine build script
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: declares the watch
//!   list through `Compositional::Build::Build` and compiles `Proto/Vine.proto`
//!   with `tonic_prost_build`, writing `vine.rs` (messages, clients and
//!   servers, included by `crate::Generated`) and `VineDescriptor.bin` (the
//!   `FileDescriptorSet`, read by `crate::Protocol`) into `OUT_DIR`.
//! - `MUST` write both artifacts under `OUT_DIR`; no path outside the build
//!   directory is written.
//! - Refuses a build without `OUT_DIR` or with a protobuf compile error
//!   (`Result` from the environment lookup and `compile_protos`).
//!
//! ## Limits
//!
//! - Does not validate the `.proto` beyond what `prost` and `tonic` accept, and
//!   does not check that a consumer includes the emitted files.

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

use Compositional::Build::Build;

/// Compile the protobuf sources and emit the generated module and descriptor.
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
