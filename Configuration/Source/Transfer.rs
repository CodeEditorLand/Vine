//! # Vine::Transfer: declared representation transfers
//!
//! ## Contract
//!
//! - Declares the transfer modules `Bytes`, `Envelope`, `Stat`, `Uint64` and
//!   `TransferError`.
//! - `TransferError::TransferTransferError`: names why a representation
//!   transfer refused its input: non-canonical or overflowing `uint64`, an
//!   unsafe JSON number, an unset envelope payload, an oversized whole message,
//!   an invalid method length, or a codec failure.
//! - Refuses invalid transfers: each condition maps to a named
//!   `TransferError::TransferTransferError` variant (mechanism: `Result` and
//!   the `thiserror` enum).
//!
//! ## Limits
//!
//! - Declares the transfer modules and owns the shared error enum; each child
//!   owns its checks.
//! - Does not implement a transfer itself.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Bytes;

pub mod Envelope;

pub mod Stat;

pub mod TransferError;

pub mod Uint64;
