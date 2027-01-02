//! # Vine::Route::Environment::Env::EnvShell: shell-dimension environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandShell"`: environment variable naming the shell
//!   dimension.
//!
//! ## Limits
//!
//! - A name only.

/// Environment variable naming the shell dimension.
pub const Const: &str = Common::Domain::Route::Environment::Shell;
