//! # Vine::Route::Security::PolicyResolve::Policy_From_Env: policy from environment
//!
//! ## Contract
//!
//! - `Fn() -> Policy::RoutePolicy`: resolves the Vine policy from the
//!   environment.
//!
//! ## Limits
//!
//! - Reads the environment through `Route::Environment::EnvRead::From_Env::Fn`.

/// Resolves the Vine policy from the environment.
pub fn Fn() -> Policy::RoutePolicy { Policy_Of::Fn(&From_Env::Fn()) }

use super::{
	super::{super::Environment::EnvRead::From_Env, Policy},
	Policy_Of,
};
