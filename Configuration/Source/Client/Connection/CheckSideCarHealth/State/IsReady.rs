//! # Client::Connection::CheckSideCarHealth::State::IsReady: ready predicate
//!
//! ## Contract
//!
//! - `Fn(self) -> bool`: true only for `Enum::Ready`.
//!
//! ## Limits
//!
//! - Does not treat `Degraded` or `Absent` as ready.

impl CheckSideCarHealthStateEnum {

	/// True only for [`Enum::Ready`].
	pub fn IsReady(self) -> bool { self == CheckSideCarHealthStateEnum::Ready }
}

use super::CheckSideCarHealthStateEnum;
