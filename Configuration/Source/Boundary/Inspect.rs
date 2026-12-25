//! # Vine::Boundary::Inspect: report scan helpers
//!
//! ## Contract
//!
//! - Declares the scan helpers `Marked_Generated`, `Named_Files`, `Rust_Files`,
//!   `Manifest_Files`, `Row_Surfaces` and `Proto_RPCs`.
//! - `MUST` keep the helpers private to the boundary module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Manifest_Files;

pub mod Marked_Generated;

pub mod Named_Files;

pub mod Proto_RPCs;

pub mod Row_Surfaces;

pub mod Rust_Files;
