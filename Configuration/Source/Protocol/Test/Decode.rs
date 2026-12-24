//! # Vine::Protocol::Test::Decode: descriptor decoding tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `EmptyInputDecodesToNoFiles`,
//!   `SourceAndDescriptorAgree`, `TruncatedInputStopsInsteadOfPanicking`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod EmptyInputDecodesToNoFiles;

mod SourceAndDescriptorAgree;

mod TruncatedInputStopsInsteadOfPanicking;
