//! # Vine::Error::Result: the convenience result alias
//!
//! ## Contract
//!
//! - `Type<T>`: alias for `std::result::Result<T, VineError::Enum>`.
//!
//! ## Limits
//!
//! - A type alias only.

/// Convenience `Result` alias for Vine operations.
///
/// Shortens `Result<T, VineError::Enum>` throughout the crate and for
/// consumers.
pub type ErrorResultType<T> = std::result::Result<T, VineError::ErrorVineError>;

use super::VineError;
