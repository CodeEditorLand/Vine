//! # Vine::Route::Environment::Table::Profiles: build profile -> route preset mapping
//!
//! ## Contract
//!
//! - `Const: &[(&str, &str)]`: build profile -> route preset mapping, borrowed
//!   from the one authored owner `Common::Domain::Route::Profiles::Const`.
//!
//! ## Limits
//!
//! - A table view only; `Route::Security::PolicyResolve::Profile_Policy::Fn` reads it.

/// Build profile -> route preset mapping borrowed from Common's authored table.
pub const Const: &[(&str, &str)] = &Common::Domain::Route::Profiles::Const;
