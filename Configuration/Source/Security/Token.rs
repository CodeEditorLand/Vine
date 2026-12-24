//! # Vine::Security::Token: session token generation and comparison
//!
//! ## Contract
//!
//! - Declares `Store`, `GenerateToken`, `SessionToken`, `TokensMatch` and
//!   `AttachToken`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the token.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AttachToken;

pub mod GenerateToken;

pub mod SessionToken;

pub mod Store;

pub mod TokensMatch;
