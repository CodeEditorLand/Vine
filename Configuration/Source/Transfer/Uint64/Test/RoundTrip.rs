//! # Vine::Transfer::Uint64::Test::RoundTrip: exact decimal round-trips
//!
//! ## Contract
//!
//! - `Schema index`: declares `MaxRoundTrips`, `TwoPow53PlusOneIsExact`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod MaxRoundTrips;

mod TwoPow53PlusOneIsExact;
