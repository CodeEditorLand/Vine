//! # Vine::Route::Environment::Env::EnvExtensionHost: extension-host environment variable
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
pub const Const: &str = Common::Domain::Route::Environment::ExtensionHost;
