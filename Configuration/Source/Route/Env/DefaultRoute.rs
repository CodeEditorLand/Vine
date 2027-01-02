//! # Vine::Route::Environment::Env::DefaultRoute: fallback route name
//!
//! ## Contract
//!
//! - `Const: &str = "Sidecar"`: default route when the environment names none.
//!
//! ## Limits
//!
//! - A name only; `Route::Environment::EnvRead::From_Env::Fn` falls back to it.

/// Default route when the environment names none.
pub const Const: &str = Common::Domain::Route::Environment::Default;
