//! # Vine::Route::Env::EnvProfile: build-profile environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandProfile"`: environment variable naming a build profile
//!   mapped onto a route preset.
//!
//! ## Limits
//!
//! - A name only; `From_Env::Fn` maps the profile through
//!   `Table::Profiles::Const`.

/// Environment variable naming a build profile mapped onto a route preset.
pub use Common::Domain::Route::Environment::Profile as Const;
