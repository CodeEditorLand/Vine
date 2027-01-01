//! # Vine::Route::Env::EnvRoute: route environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandRoute"`: environment variable naming the route
//!   (`Server`, `Sidecar`, `IPC`, ...).
//!
//! ## Limits
//!
//! - A name only; `From_Env::Fn` reads it.

/// Environment variable naming the route (`Server`, `Sidecar`, `IPC`,
/// ...).
pub use Common::Domain::Route::Environment::Route as Const;
