//! # Vine::Route::Table: route, profile and overlay tables
//!
//! ## Contract
//!
//! - Declares `Routes`, `Profiles` and `Overlays`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the tables.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Overlays;

pub mod Profiles;

pub mod Routes;
