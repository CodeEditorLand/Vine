//! # Vine::Transfer::Stat: what `StatResponse` can and cannot carry
//!
//! ## Contract
//!
//! - `Schema::StatResponse`: the one typed `StatResponse` Schema descriptor row
//!   owner: four typed wire-field rows (`Field::StatFieldRow`), three absent
//!   attribute rows and four consumer obligation rows, validated by
//!   `Schema::Validate`.
//! - `MUST` report an absent attribute as absent, never as zero or `now()`.
//! - `MUST NOT` change units: `Size` is bytes and `Mtime` is milliseconds.
//!
//! ## Limits
//!
//! - Declaration and test-only assertion; it does not build a `Stat` DTO or
//!   enforce obligations at runtime.
//! - The mapping is asserted against the compiled `Proto/Vine.proto` descriptor
//!   in tests; it does not read the wire at runtime.
//!
//! Because: Common's `Stat` DTO has fields the wire lacks, and treating similar
//! types as lossless is the defect this record prevents.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Field;

pub mod Schema;

#[cfg(test)]
mod Test;
