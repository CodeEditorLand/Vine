//! # Vine::Transfer::Stat: what `StatResponse` can and cannot carry
//!
//! ## Contract
//!
//! - `Field::Struct`: one wire field with its `Wire` name, `Semantic` meaning,
//!   and `Unit`.
//! - `Field::Const: &[Field::Struct]`: maps the four `StatResponse` wire
//!   fields (`IsFile`, `IsDirectory`, `Size`, `Mtime`) to their semantic
//!   meaning and unit.
//! - `Absent::Const: &[&str]`: lists semantic attributes the wire cannot carry
//!   (`creationTime`, link type, `permissions`).
//! - `Obligations::Const: &[&str]`: states consumer obligations for absent
//!   values, link reporting, large `Size`, and combined native file type.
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

pub mod Absent;

pub mod Field;

pub mod Obligations;

#[cfg(test)]
mod Test;
