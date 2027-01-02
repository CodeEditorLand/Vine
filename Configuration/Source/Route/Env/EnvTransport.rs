//! # Vine::Route::Environment::Env::EnvTransport: renderer-transport environment variable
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
pub const Const: &str = Common::Domain::Route::Environment::Transport;
