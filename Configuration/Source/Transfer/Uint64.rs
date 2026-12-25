//! # Vine::Transfer::Uint64: exact 64-bit values across a JavaScript boundary
//!
//! ## Contract
//!
//! - `Parse::Fn(<Text>) -> Result<u64, TransferError::Enum>`: parses canonical
//!   decimal text (no leading zero except `"0"`, ASCII digits only, at most 20
//!   bytes) into `u64`.
//! - `Format::Fn(<Value>) -> String`: formats a `u64` as canonical decimal
//!   text.
//! - `ToJSON::Fn(<Value>) -> Value`: emits a JSON number when `Value <=
//!   MaxSafeInteger::Const`, otherwise a decimal string.
//! - `FromJSON::Fn(<Encoded>) -> Result<u64, TransferError::Enum>`: accepts a
//!   JSON string through `Parse::Fn`, and a JSON number only when it is an
//!   unsigned integer `<= MaxSafeInteger::Const`.
//! - Refuses a non-canonical string: empty, leading zero, sign, whitespace, or
//!   non-digit returns `TransferError::Enum::NotCanonical` (mechanism: `Result`
//!   guards).
//! - Refuses an overflowing string: more than 20 bytes or a parse overflow
//!   returns `TransferError::Enum::Overflow` (mechanism: `Result`).
//! - Refuses a JSON number above `MaxSafeInteger::Const`: returns
//!   `TransferError::Enum::RequiresString`; a non-integer or other JSON value
//!   returns `NotCanonical` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not accept scientific notation, signs, whitespace, or hex.
//! - Does not guarantee that a sender which already rounded a JSON number is
//!   detectable; it only refuses numbers above the safe integer.
//! - `FromJSON::Fn` does not accept JSON booleans, null, arrays, or objects.
//!
//! Because: `ChannelId`, request identifiers, `Size` and `Mtime` are `uint64`,
//! while a JavaScript `Number` holds only 53 bits exactly and silently rounds
//! above `2^53-1`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Format;

pub mod FromJSON;

pub mod MaxSafeInteger;

pub mod Parse;

pub mod ToJSON;

#[cfg(test)]
mod Test;
