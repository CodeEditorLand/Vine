//! # Vine::Multiplexer::Test::Decode: response decoding tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `AStreamClosureIsNotARemoteRefusal`,
//!   `AValidJSONResultDecodes`, `AnEmptySuccessfulResultIsNull`,
//!   `AnErrorOnlyResponseKeepsTheRemoteError`,
//!   `AnErrorWithAnEmptyResultIsNotADecodeFailure`,
//!   `AnInvalidJSONResultIsAProtocolViolation`, `APeerCancellationIsTyped`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod AStreamClosureIsNotARemoteRefusal;

mod AValidJSONResultDecodes;

mod AnEmptySuccessfulResultIsNull;

mod AnErrorOnlyResponseKeepsTheRemoteError;

mod AnErrorWithAnEmptyResultIsNotADecodeFailure;

mod AnInvalidJSONResultIsAProtocolViolation;

mod APeerCancellationIsTyped;
