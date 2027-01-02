//! # Vine::Route::Environment::Env::EnvProfile: build-profile environment variable
//!
//! ## Contract
//!
//! - `Const: &str = "LandProfile"`: environment variable naming a build profile
//!   mapped onto a route preset.
//!
//! ## Limits
//!
//! - A name only; `Route::Environment::EnvRead::From_Env::Fn` maps the profile through
//!   `Table::Profiles::Const`.

/// Environment variable naming a build profile mapped onto a route preset.
pub const Const: &str = Common::Domain::Route::Environment::Profile;
