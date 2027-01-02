//! # Vine::Server::Notification::UI::Output::OutputChannelFamily: git-family channel names
//!
//! ## Contract
//!
//! - `Fn(<Channel>) -> bool`: true when the channel is `git`, `source control`
//!   or `scm`, compared ASCII case-insensitively.
//!
//! ## Limits
//!
//! - Exact channel names only; does not trim or match prefixes.

/// Whether a channel name belongs to the git family.
pub(crate) fn Fn(Channel: &str) -> bool {
	Channel.eq_ignore_ascii_case("git")
		|| Channel.eq_ignore_ascii_case("source control")
		|| Channel.eq_ignore_ascii_case("scm")
}
