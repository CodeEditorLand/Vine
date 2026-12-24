//! # Vine::Route::PolicyResolve::Policy_From_Env: policy from environment
//!
//! ## Contract
//!
//! - `Fn() -> Policy::Struct`: resolves the Vine policy from the environment.
//!
//! ## Limits
//!
//! - Reads the environment through `EnvRead::From_Env::Fn`.

use super::super::super::Environment::EnvRead::From_Env;

use super::super::Policy;

use super::Policy_Of;

/// Resolves the Vine policy from the environment.
pub fn Fn() -> Policy::Struct { Policy_Of::Fn(&From_Env::Fn()) }
