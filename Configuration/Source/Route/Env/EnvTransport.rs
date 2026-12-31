//! # Vine::Route::Env::EnvTransport: renderer-transport environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandTransport"`: environment variable naming the renderer
//!   transport dimension.
//!
//! ## Limits
//!
//! - A name only.

/// Environment variable naming the renderer transport dimension.
pub use Common::Domain::Route::Environment::Transport as Const;
