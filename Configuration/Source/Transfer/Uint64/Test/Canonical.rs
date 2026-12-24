//! # Vine::Transfer::Uint64::Test::Canonical: canonical decimal text acceptance and refusal
//!
//! ## Contract
//!
//! - `Schema index`: declares `EmptyIsRefused`, `LeadingZeroIsRefused`,
//!   `NonDigitIsRefused`, `SignIsRefused`, `WhitespaceIsRefused`,
//!   `ZeroIsCanonical`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod EmptyIsRefused;

mod LeadingZeroIsRefused;

mod NonDigitIsRefused;

mod SignIsRefused;

mod WhitespaceIsRefused;

mod ZeroIsCanonical;
