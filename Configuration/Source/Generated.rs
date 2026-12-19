//! # Vine::Generated: prost/tonic output for `Proto/Vine.proto`
//!
//! ## Contract
//!
//! - Includes `$OUT_DIR/vine.rs` - the prost/tonic output for
//!   `Proto/Vine.proto` (messages, service clients and servers) - under the
//!   stable `Vine::Generated` path, so consumers never name a build directory.
//! - `MUST NOT` be hand-edited: `vine.rs` is regenerated on every build.
//!
//! ## Limits
//!
//! - Defines no item of its own; every type here comes from the generated file.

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
