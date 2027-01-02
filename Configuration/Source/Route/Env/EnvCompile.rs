//! # Vine::Route::Environment::Env::EnvCompile: compile-flavour environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandCompile"`: environment variable naming the compile
//!   flavours (comma-separated).
//!
//! ## Limits
//!
//! - A name only.

/// Environment variable naming the compile flavours (comma-separated).
pub const Const: &str = Common::Domain::Route::Environment::Compile;
