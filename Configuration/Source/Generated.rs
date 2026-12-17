//! # Vine::Generated: prost/tonic output for `Proto/Vine.proto`
//!
//! ## What this is
//!
//! The prost/tonic output for `Proto/Vine.proto` (messages, service clients
//! and servers). The build script writes it into `OUT_DIR` and this module
//! includes that generated file under the stable `Vine::Generated` path, so
//! consumers never name a build directory.
//!
//! ## What it refuses
//!
//! - A hand-edited generated module: the only content here is the generated
//!   file plus the documentation above it; `vine.rs` is regenerated on every
//!   build.

#![allow(
	clippy::all,
	unused_imports,
	unknown_lints,
	non_shorthand_field_patterns,
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_variables,
	unused_assignments
)]

// The emitted file is named after the `.proto` source (`Proto/vine.proto` ->
// `vine.rs`), not after the protobuf package. The literal is verified by the
// build: a rename fails to compile instead of silently including a stale file.
include!(concat!(env!("OUT_DIR"), "/vine.rs"));
