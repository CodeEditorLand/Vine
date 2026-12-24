//! # Vine::Route::EnvRead: read the route record from the environment
//!
//! ## Contract
//!
//! - Declares `Env_Value`, `Preset_Of_Profile` and `From_Env`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the reads.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Env_Value;

pub mod From_Env;

pub mod Preset_Of_Profile;
