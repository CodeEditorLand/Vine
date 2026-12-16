//! # Vine::DevLog
//!
//! Tag-gated, debug-only logging macro. Gates on `cfg!(debug_assertions)`
//! and the `LAND_DEV_LOG` environment variable, then emits through the
//! `log` crate so the embedder's configured logger (Air's `env_logger`,
//! Mountain's tracing layer, ...) decides where it lands.
//!
//! ## Usage
//!
//! ```ignore
//! use Vine::dev_log;
//!
//! dev_log!("grpc", "Connecting to sidecar '{}' at '{}'", id, addr);
//! ```
//!
//! ## Tag filter
//!
//! `LAND_DEV_LOG` accepts:
//! - unset / empty - no dev-log output (release default).
//! - `all` - every tag emits.
//! - comma-separated tags (e.g. `LAND_DEV_LOG=grpc,vine,boot`) - only the
//!   listed tags emit.
//!
//! The check is `O(1)` for `all` and `O(tag-count)` for the list form.
//! Release builds short-circuit at the `cfg!(debug_assertions)` gate so the
//! environment read never executes.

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
