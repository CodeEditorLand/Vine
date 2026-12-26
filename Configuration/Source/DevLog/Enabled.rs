//! # DevLog::Enabled: the tag filter
//!
//! ## Contract
//!
//! - `Fn(<Tag>) -> bool`: reads `LAND_DEV_LOG` on every call. Unset or empty is
//!   `false`; `all`, `1` or `true` is `true`; otherwise the tag matches when it
//!   equals (trimmed, ASCII case-insensitive) one comma-separated entry.
//!
//! ## Limits
//!
//! - Does not cache: the variable is re-read per call so a test that flips it
//!   per case still sees the change.
//!
//! Because: a `OnceLock`-backed parse would pin the value at boot.

/// Whether `dev_log!` emits for `Tag` under the current `LAND_DEV_LOG` value.
///
/// An unset variable is `false`, so an unconfigured build logs nothing.
pub fn Fn(Tag:&str) -> bool {

	let Filter =
		V!(Take_Ok_Or(std::env::var("LAND_DEV_LOG"), Value, _, return false));

	if Filter.is_empty() {
		return false;
	}

	if Filter == "all" || Filter == "1" || Filter == "true" {
		return true;
	}

	Filter.split(',').any(|Entry| Entry.trim().eq_ignore_ascii_case(Tag))
}
