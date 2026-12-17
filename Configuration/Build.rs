//! # Vine::Build: Vine build script
//!
//! ## What this is
//!
//! Compiles `Proto/Vine.proto` with `tonic_prost_build` into `OUT_DIR`:
//! `Vine.rs` (messages, clients and servers, included by `crate::Generated`)
//! and `VineDescriptor.bin` (the `FileDescriptorSet`, read by
//! `crate::Protocol::Descriptor`).
//!
//! ## What it refuses
//!
//! - Writing into the source tree (a build script owns `OUT_DIR` only; the
//!   tracked `Generated/vine.rs` is a pre-migration witness, no longer
//!   compiled); a build without a descriptor is a build failure.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use Backplane::Build::Build;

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
