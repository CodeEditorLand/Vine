//! # Vine::Route::Environment::Env::EnvRoute: route environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandRoute"`: environment variable naming the route
//!   (`Server`, `Sidecar`, `IPC`, ...).
//!
//! ## Limits
//!
//! - A name only; `Route::Environment::EnvRead::From_Env::Fn` reads it.

/// Environment variable naming the route (`Server`, `Sidecar`, `IPC`,
/// ...).
pub const Const: &str = Common::Domain::Route::Environment::Route;
