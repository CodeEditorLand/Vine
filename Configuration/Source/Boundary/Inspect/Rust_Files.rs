//! # Vine::Boundary::Inspect::Rust_Files: Rust-source collector
//!
//! ## Contract
//!
//! - `Fn(Dir, Out)`: collects every `*.rs` under `Dir`, sorted.
//!
//! ## Limits
//!
//! - Delegates to `Common::Boundary::Rust_Files`.

use std::path::{Path, PathBuf};

/// Collects every `*.rs` under `Dir`, sorted.
pub(in crate::Boundary) fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	Common::Boundary::Rust_Files(Dir, Out);
}
