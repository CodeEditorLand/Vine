//! # Vine::Route::Env::EnvExtensionHost: extension-host environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandExtensionHost"`: environment variable naming the
//!   extension-host dimension.
//!
//! ## Limits
//!
//! - A name only.

/// Environment variable naming the extension-host dimension.
pub use Common::Domain::Route::Environment::ExtensionHost as Const;
