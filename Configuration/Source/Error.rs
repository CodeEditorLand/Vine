//! # Vine::Error: structured error types
//!
//! ## Contract
//!
//! - `VineError::ErrorVineError`: the canonical structured error enum for every
//!   fallible Vine operation - connection, RPC, serialization, transport and
//!   internal categories.
//! - `Delivery::ErrorDelivery`: the typed transport outcome of one attempt;
//!   `Delivery::IsSafeToFallback` is `true` only for `NotAdmitted` and
//!   `NotSent`.
//! - `VineError::IsRecoverable`: `true` for `RequestTimeout`,
//!   `ConnectionFailed`, `ConnectionLost` and `TonicTransportError`.
//! - `VineError::ToTonicStatus`: maps each variant to a gRPC code; `Delivery`
//!   is mapped by its own variant.
//! - `Result::ErrorResultType<T>`: alias for `std::result::Result<T,
//!   VineError::ErrorVineError>`.
//!
//! ## Limits
//!
//! - Nothing at this level: it is the error type itself; every fallible Vine
//!   operation returns it.
//!
//! Because: collapsing a remote application error, a local codec failure and an
//! unknown outcome into one string made the streaming path fall back to unary
//! after a request that had already executed.

pub mod Classification;

pub mod Delivery;

pub mod Result;

pub mod VineError;
