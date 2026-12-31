//! # Vine::Route::Env::EnvWorkbench: workbench-dimension environment variable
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
pub use Common::Domain::Route::Environment::Workbench as Const;
