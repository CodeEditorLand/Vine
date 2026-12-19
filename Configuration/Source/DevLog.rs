//! # Vine::DevLog: tag-gated, debug-only logging
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, <Args...>)`: formats the message and emits
//!   `::log::debug!` with `target: <Tag>` only when `cfg!(debug_assertions)`
//!   and `Enabled::Fn(<Tag>)` are both true.
//! - `MUST` short-circuit in a release build before reading `LAND_DEV_LOG`.
//! - `MUST` leave routing to the embedder's `log` logger.
//!
//! ## Limits
//!
//! - Does not capture or persist logs; with no logger installed the record is
//!   dropped.

pub mod Enabled;

pub mod Now;

/// Tag-gated dev log. Compiled out in release builds via the
/// `cfg!(debug_assertions)` short-circuit.
///
/// Emits through the `log` crate so the embedder's logger decides routing.
/// Mountain's tracing subscriber and Air's `env_logger` both pick this up
/// automatically without further wiring.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {{
		if cfg!(debug_assertions) && $crate::DevLog::Enabled::Fn($Tag) {
			let Message = format!($($Argument)*);

			::log::debug!(target: $Tag, "{}", Message);
		}
	}};
}
