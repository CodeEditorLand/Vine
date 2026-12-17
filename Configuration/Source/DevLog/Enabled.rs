//! # DevLog::Enabled: the tag filter
//!
//! ## What this is
//!
//! Whether `dev_log!` emits for a tag, read from `LAND_DEV_LOG`: unset or empty
//! emits nothing, `all` / `1` / `true` emits everything, and a comma-separated
//! list emits only the tags it names.
//!
//! ## Why it exists
//!
//! The variable is read on every call rather than cached, so a test that flips
//! it per case still sees the change - a `OnceLock`-backed parse would pin the
//! value at boot.
//!
//! ## What it refuses
//!
//! - A silent default: an unset variable is `false`, so release builds log
//!   nothing.

pub fn Fn(Tag:&str) -> bool {

	let Filter = match std::env::var("LAND_DEV_LOG") {
		Ok(Value) => Value,

		Err(_) => return false,
	};

	if Filter.is_empty() {
		return false;
	}

	if Filter == "all" || Filter == "1" || Filter == "true" {
		return true;
	}

	Filter.split(',').any(|Entry| Entry.trim().eq_ignore_ascii_case(Tag))
}
