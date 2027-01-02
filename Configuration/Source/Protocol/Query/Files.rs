//! # Vine::Protocol::Query::Files: decode the embedded descriptor set
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Protocol::Contract::File::FileRow>`: decodes the embedded `FileDescriptorSet`
//!   from `Artifact::Const` through `Decode::ParseSet::Fn`.
//!
//! ## Limits
//!
//! - Reports only what the compiled bytes contain.

/// Decode the embedded descriptor set.
pub fn Fn() -> Vec<File::FileRow> { ParseSet::Fn(Artifact::Const) }

use crate::Protocol::{Artifact, Contract::File, Decode::ParseSet};
