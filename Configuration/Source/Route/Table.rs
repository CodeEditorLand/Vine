//! # Vine::Route::Environment::Table: route, profile and overlay tables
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

#[path = "Table/Overlays.rs"]
pub mod Overlays;

#[path = "Table/Profiles.rs"]
pub mod Profiles;

#[path = "Table/Routes.rs"]
pub mod Routes;
