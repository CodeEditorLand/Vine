//! # Vine::Boundary::Rule::ForbiddenTokens: research/driver artifacts refused
//!
//! ## Contract
//!
//! - `Const`: research/driver artifacts that must never be read by the product
//!   plane (`Keys.json`, `Keys.rs`, `Research/`, `Policy.json`, `Schema.json`,
//!   `Dictionary.json`, `Protocol.json`, `Shortcuts.json`).
//!
//! ## Limits
//!
//! - A view of `Common::Boundary::FORBIDDEN_TOKENS`, which owns the list.

/// Research/driver artifacts the product plane must never reference.
pub const Const: &'static [&str] = Common::Boundary::FORBIDDEN_TOKENS;
