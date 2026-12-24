//! # Vine::Protocol::Test::Fields: descriptor field shape tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `EnvelopeFieldKeepTheirTags`,
//!   `EveryFieldHasAPositiveNumber`, `StatResponseKeepsItsFourTags`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod EnvelopeFieldKeepTheirTags;

mod EveryFieldHasAPositiveNumber;

mod StatResponseKeepsItsFourTags;
