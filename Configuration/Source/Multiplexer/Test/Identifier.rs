//! # Vine::Multiplexer::Test::Identifier: request identifier allocation tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `ExhaustedIdentifiersAreRefused`,
//!   `IdentifierAllocationNeverReturnsZero`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod ExhaustedIdentifiersAreRefused;

mod IdentifierAllocationNeverReturnsZero;
