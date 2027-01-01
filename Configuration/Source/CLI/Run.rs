//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because `Export` needs
//!   `--Out`.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a descriptor with no service or no message, and a write or
//!   serialization failure (mechanism: `Result<(), String>`).
//!
//! ## Limits
//!
//! - Does not create parent directories, and does not guarantee the write is
//!   atomic.
//!
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Export` is a private helper used by the `Export`
//! arm alone.

mod Export;

/// Dispatch one parsed verb to the helper that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the export fails.
pub fn Fn(Verb:Option<CLIVerbEnum>) -> Result<(), String> {

	match Verb {
		Some(CLIVerbEnum::Export { Out }) => Export::Fn(&Out),

		None => {
			Err(String::from(
				"DescriptorMain needs a verb: Export --Out <path>",
			))
		},
	}
}

use crate::CLI::Verb::CLIVerbEnum;
