//! # Vine::Protocol::Artifact: the compiled descriptor bytes
//!
//! ## Contract
//!
//! - `Const`: the compiled `FileDescriptorSet` for `Proto/Vine.proto`, written
//!   by the build script.
//!
//! ## Limits
//!
//! - Named `Const` in module `Artifact` rather than `Bytes`: a constant named
//!   `Bytes` would turn every `Bytes:&[u8]` parameter into a refutable const
//!   pattern.

/// The compiled `FileDescriptorSet` for `Proto/Vine.proto`, written by the
/// build script.
pub const Const: &[u8] =
	include_bytes!(concat!(env!("OUT_DIR"), "/VineDescriptor.bin"));
