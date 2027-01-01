//! # Client::State::Shared::Test: shared client state tests
//!
//! ## Contract
//!
//! - Exercises the message-size ceiling and the boundary of
//!   `Operations::ValidateMessageSize::Fn`.
//!
//! ## Limits
//!
//! - Unit tests only.

/// `ValidateMessageSize` accepts the ceiling and refuses one byte above it.
#[test]
fn MessageSizeBoundaryIsExact() {

	let Limit = Message::Const;

	assert_eq!(Limit, crate::Policy::Transport::MaxMessageBytes::Const);

	let Above = vec![0u8; Limit + 1];

	assert!(ValidateMessageSize(&vec![0u8; Limit]).is_ok());

	match ValidateMessageSize(&Above) {
		Err(VineError::MessageTooLarge { ActualSize, MaxSize }) => {
			assert_eq!(ActualSize, Limit + 1);

			assert_eq!(MaxSize, Limit);
		},

		Other => panic!("expected MessageTooLarge, got {Other:?}"),
	}
}

use super::{
	Limits::Message,
	Operations::ValidateMessageSize::Fn as ValidateMessageSize,
};

use crate::Error::VineError::ErrorVineError as VineError;
