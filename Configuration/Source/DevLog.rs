//! # Vine::DevLog: tag-gated, debug-only logging
//!
//! ## What this is
//!
//! The `dev_log!` macro and its `Enabled`/`Now` children: gates on
//! `cfg!(debug_assertions)` and `LAND_DEV_LOG` (`all`, or comma-separated
//! tags), then emits through the `log` crate so the embedder's logger decides
//! routing.
//!
//! ## What it refuses
//!
//! - A release build: short-circuits at `cfg!(debug_assertions)` so the
//!   environment read never runs; unset/empty `LAND_DEV_LOG` emits nothing.

pub mod Enabled;

pub mod Now;

/// Tag-gated dev log. Compiled out in release builds via
/// `cfg!(debug_assertions)` short-circuit.
///
/// The body of the macro lives in this crate's `log` crate facade so the
/// embedder's logger decides routing. Mountain's tracing subscriber + Air's
/// `env_logger` both pick this up automatically without further wiring.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {{
		if cfg!(debug_assertions) && $crate::DevLog::Enabled::Fn($Tag) {
			let Message = format!($($Argument)*);

			::log::debug!(target: $Tag, "{}", Message);
		}
	}};
}
