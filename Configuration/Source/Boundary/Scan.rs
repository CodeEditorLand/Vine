//! # Vine::Boundary::Scan: the shared boundary scanner shape
//!
//! ## Contract
//!
//! - Declares `Scan_Text`, `Deps_Of` and `Facades_Of` as views of
//!   `Rule::{Scan_Text,Deps_Of,Facades_Of}::Fn` so
//!   `Common::Boundary_Helper_Tests!` finds `Scan::<Name>::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children delegate to `Rule`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Deps_Of;

pub mod Facades_Of;

pub mod Scan_Text;
