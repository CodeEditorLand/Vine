//! # Vine::Error::Classification: is this failure the connection, or the call?
//!
//! ## Contract
//!
//! - `Of::Fn(<Status>) -> Class::ClassificationClass`: reads the gRPC code;
//!   `Unavailable` is `Class::ClassificationClass::Transport`, every other code
//!   is `Class::ClassificationClass::Application`.
//! - `IsTransportFailure::Fn(<Status>) -> bool`: `true` only when `Of::Fn`
//!   returns `Class::ClassificationClass::Transport`.
//! - `MUST NOT` guess from the message text.
//!
//! ## Limits
//!
//! - Does not inspect the message, the endpoint or call history; the code is
//!   the only input.
//!
//! Because: `RecordSideCarFailure` counted every status as a connection
//! failure, so an `InvalidArgument` or a `PermissionDenied` from a healthy
//! peer could evict the client after ten calls; only `Unavailable` says the
//! transport is not carrying calls.

pub mod Class;

pub mod IsTransportFailure;

pub mod Of;
