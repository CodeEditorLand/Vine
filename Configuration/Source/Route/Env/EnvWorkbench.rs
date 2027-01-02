//! # Vine::Route::Environment::Env::EnvWorkbench: workbench-dimension environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandWorkbench"`: environment variable naming the workbench
//!   dimension.
//!
//! ## Limits
//!
//! - A name only.

/// Environment variable naming the workbench dimension.
pub const Const: &str = Common::Domain::Route::Environment::Workbench;
