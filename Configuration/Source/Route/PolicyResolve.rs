//! # Vine::Route::PolicyResolve: map profiles, overlays and records onto policy
//!
//! ## Contract
//!
//! - Declares `Profile_Policy`, `Overlay_Policy`, `Policy_Of`, `Policy_From_Env`
//!   and `Policy_By_Name`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the mappings.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Overlay_Policy;

pub mod Policy_By_Name;

pub mod Policy_From_Env;

pub mod Policy_Of;

pub mod Profile_Policy;
