//! # Vine::Multiplexer::Test::Delivery: delivery fallback safety tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `OnlyNotAdmittedAndNotSentAreSafeToReplay`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod OnlyNotAdmittedAndNotSentAreSafeToReplay;
