//! # Vine::Route::Environment::EnvRead: read the route record from the environment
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

#[path = "EnvRead/Env_Value.rs"]
pub mod Env_Value;

#[path = "EnvRead/From_Env.rs"]
pub mod From_Env;

#[path = "EnvRead/Preset_Of_Profile.rs"]
pub mod Preset_Of_Profile;
