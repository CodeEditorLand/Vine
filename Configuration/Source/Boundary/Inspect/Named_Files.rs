//! # Vine::Boundary::Inspect::Named_Files: named-file collector
//!
//! ## Contract
//!
//! - `Fn(Dir, Names, Out)`: collects files under `Dir` whose name is one of
//!   `Names`.
//!
//! ## Limits
//!
//! - Delegates to `Common::Boundary::Named_Files`.

/// Collects files under `Dir` whose name is one of `Names`.
pub(in crate::Boundary) fn Fn(Dir:&Path, Names:&[&str], Out:&mut Vec<String>) {

	Common::Boundary::Named_Files(Dir, Names, Out);
}

use std::path::Path;
