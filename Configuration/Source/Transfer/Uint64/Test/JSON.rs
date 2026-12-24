//! # Vine::Transfer::Uint64::Test::JSON: safe-integer JSON encoding and decoding
//!
//! ## Contract
//!
//! - `Schema index`: declares `NumberAboveSafeIsRefused`, `OtherJSONIsRefused`,
//!   `SafeValuesAreNumbers`, `StringAboveSafeIsAccepted`,
//!   `UnsafeValuesAreStrings`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod NumberAboveSafeIsRefused;

mod OtherJSONIsRefused;

mod SafeValuesAreNumbers;

mod StringAboveSafeIsAccepted;

mod UnsafeValuesAreStrings;
