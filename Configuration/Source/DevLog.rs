//! # Vine::DevLog: tag-gated, debug-only logging
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, <Args...>)`: emits `::log::debug!` with
//!   `target: <Tag>` only in debug builds (`cfg(debug_assertions)`) when
//!   `Enabled::Fn(<Tag>)` is true. The body is removed before type-checking in
//!   release builds, and `log::debug!` formats lazily only when a logger has
//!   debug enabled, so a disabled call formats nothing.
//! - `MUST` short-circuit in a release build before reading `LAND_DEV_LOG`.
//! - `MUST` leave routing to the embedder's `log` logger.
//!
//! ## Limits
//!
//! - Does not capture or persist logs; with no logger installed the record is
//!   dropped.

pub mod Enabled;

pub mod Now;

/// Tag-gated dev log. Compiled out in release builds via
/// `#[cfg(debug_assertions)]`, which removes the tag expression, the format
/// arguments and the `log::debug!` call from the expansion entirely.
///
/// Emits through the `log` crate so the embedder's logger decides routing.
/// Mountain's tracing subscriber and Air's `env_logger` both pick this up
/// automatically without further wiring.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(debug_assertions)]
		{
			if $crate::DevLog::Enabled::Fn($Tag) {
				::log::debug!(target: $Tag, $($Argument)*);
			}
		}
	}};
}
