//! # Vine::Error::VineError::ImplFromPoisonError: poisoned-lock conversion
//!
//! ## Contract
//!
//! - Implements `From<PoisonError<MutexGuard<'_, T>>>` for `VineError::ErrorVineError`,
//!   mapping to `InternalLockError`.
//!
//! ## Limits
//!
//! - The message includes the poison error text.

impl<T> From<PoisonError<MutexGuard<'_, T>>> for ErrorVineError {

	fn from(Error:PoisonError<MutexGuard<'_, T>>) -> Self {
		ErrorVineError::InternalLockError(format!(
			"Shared state lock poisoned: {}",

			Error
		))
	}
}

use std::sync::{MutexGuard, PoisonError};

use super::ErrorVineError;
