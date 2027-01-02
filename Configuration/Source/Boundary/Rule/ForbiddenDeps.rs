//! # Vine::Boundary::Rule::ForbiddenDeps: research/driver crates refused
//!
//! ## Contract
//!
//! - `Const`: research/driver crates the product build must never depend on
//!   (`Water`, `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`,
//!   `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Compile`,
//!   `Keys`, `Research`, `Driver`).
//!
//! ## Limits
//!
//! - A view of `Common::Boundary::FORBIDDEN_DEPS`, which owns the list.

/// Research/driver crates the product build must never depend on.
pub const Const: &'static [&str] = Common::Boundary::FORBIDDEN_DEPS;
