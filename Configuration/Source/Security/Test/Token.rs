//! # Vine::Security::Test::Token: session token generation, comparison and metadata tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `AttachTokenInsertsMetadata`,
//!   `GeneratedTokensAreUnique`, `GeneratedTokensAreWellFormed`,
//!   `TokenComparisonRejectsMismatches`, `TokenComparisonRequiresExactBytes`,
//!   `TokenMetadataKeyIsValid`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod AttachTokenInsertsMetadata;

mod GeneratedTokensAreUnique;

mod GeneratedTokensAreWellFormed;

mod TokenComparisonRejectsMismatches;

mod TokenComparisonRequiresExactBytes;

mod TokenMetadataKeyIsValid;
