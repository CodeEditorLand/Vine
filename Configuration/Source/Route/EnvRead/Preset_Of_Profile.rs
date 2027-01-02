//! # Vine::Route::Environment::EnvRead::Preset_Of_Profile: profile preset lookup
//!
//! ## Contract
//!
//! - `Fn(Profile) -> Option<&'static str>`: maps a profile name onto its preset
//!   name.
//!
//! ## Limits
//!
//! - Reads `Table::Profiles::Const` only.

/// Maps a profile name onto its preset name.
pub(super) fn Fn(Profile: &str) -> Option<&'static str> {
	Profiles::Const
		.iter()
		.find(|(Name, _)| *Name == Profile)
		.map(|(_, Preset)| *Preset)
}

use super::super::Table::Profiles;
