#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

//! # Vine build.rs
//!
//! Compiles `Proto/Vine.proto` with `tonic_prost_build` and writes every
//! output into `OUT_DIR`:
//!
//! - `Vine.rs` - the generated Rust messages, clients and servers, included by
//!   [`crate::Generated`] through `tonic::include_proto!`.
//! - `VineDescriptor.bin` - the compiled `FileDescriptorSet`, read by
//!   [`crate::Protocol::Descriptor`].
//!
//! ## What this refuses
//!
//! - Writing into the source tree. A build script owns `OUT_DIR` only; the
//!   tracked `Configuration/Source/Generated/vine.rs` is retained as a
//!   pre-migration witness and is no longer compiled.
//! - A build without a descriptor: the descriptor is the artifact other
//!   Elements consume, so its absence is a build failure, not a warning.

use Backplane::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	Directives.Watch("Proto/Vine.proto");
	Directives.Watch("Configuration/Build.rs");

	Directives.Validate()?;

	for Line in Directives.Lines() {
		println!("{Line}");
	}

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
