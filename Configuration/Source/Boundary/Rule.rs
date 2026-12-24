//! # Vine::Boundary::Rule: the boundary rules and their text scans
//!
//! ## Contract
//!
//! - Declares `ForbiddenTokens`, `ForbiddenDeps`, `GeneratedMarkers`,
//!   `Scan_Text`, `Deps_Of` and `Facades_Of`.
//! - `MUST` keep the forbidden lists and scans as views of
//!   `Common::Boundary` where it owns them.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the rules.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Deps_Of;

pub mod Facades_Of;

pub mod ForbiddenDeps;

pub mod ForbiddenTokens;

pub mod GeneratedMarkers;

pub mod Scan_Text;
