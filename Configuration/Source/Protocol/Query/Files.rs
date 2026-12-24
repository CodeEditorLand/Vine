//! # Vine::Protocol::Query::Files: decode the embedded descriptor set
//!
//! ## Contract
//!
//! - `Fn() -> Vec<File::Struct>`: decodes the embedded `FileDescriptorSet`
//!   from `Artifact::Const` through `Decode::ParseSet::Fn`.
//!
//! ## Limits
//!
//! - Reports only what the compiled bytes contain.

/// Decode the embedded descriptor set.
pub fn Fn() -> Vec<File::Struct> { ParseSet::Fn(Artifact::Const) }

use crate::Protocol::Artifact;
use crate::Protocol::Contract::File;
use crate::Protocol::Decode::ParseSet;
