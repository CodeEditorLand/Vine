//! # Vine::Route::Env::DefaultRoute: fallback route name
//!
//! ## Contract
//!
//! - `Const: &str = "Sidecar"`: default route when the environment names none.
//!
//! ## Limits
//!
//! - A name only; `From_Env::Fn` falls back to it.

/// Default route when the environment names none.
pub use Common::Domain::Route::Environment::Default as Const;
