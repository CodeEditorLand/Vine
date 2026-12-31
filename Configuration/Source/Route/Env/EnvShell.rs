//! # Vine::Route::Env::EnvShell: shell-dimension environment variable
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
pub use Common::Domain::Route::Environment::Shell as Const;
