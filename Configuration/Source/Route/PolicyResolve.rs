//! # Vine::Route::Security::PolicyResolve: map profiles, overlays and records onto policy
//!
//! ## Contract
//!
//! - Declares `Profile_Policy`, `Overlay_Policy`, `Policy_Of`,
//!   `Policy_From_Env` and `Policy_By_Name`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the mappings.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "PolicyResolve/Overlay_Policy.rs"]
pub mod Overlay_Policy;

#[path = "PolicyResolve/Policy_By_Name.rs"]
pub mod Policy_By_Name;

#[path = "PolicyResolve/Policy_From_Env.rs"]
pub mod Policy_From_Env;

#[path = "PolicyResolve/Policy_Of.rs"]
pub mod Policy_Of;

#[path = "PolicyResolve/Profile_Policy.rs"]
pub mod Profile_Policy;
