//! # Vine::Multiplexer: bidirectional streaming for the Vine bus
//!
//! ## Contract
//!
//! - One bidirectional h2 stream per sidecar: inbound notifications fan out to
//!   `Client::Dispatch::PublishNotification`, responses route to the pending
//!   `oneshot` sender, reverse-RPC requests dispatch to the installed
//!   `Multiplexer::Core::RequestHandlerFn::RequestHandlerFunction`, and `Cancel` settles the
//!   matching pending request.
//! - `Multiplexer::Core::Multiplexer::MultiplexerMultiplexer::Request(<Method>, <Parameters>,
//!   <Timeout>, <Cancel>) -> Result<Value, Delivery>`: one absolute deadline
//!   covers queue admission, serialisation and the response wait; a
//!   `Multiplexer::State::Pending::Lease` removes the correlation entry on every exit, including a
//!   dropped future.
//! - `MUST NOT` retry: every failure is a typed `Delivery`, and only
//!   `NotAdmitted`/`NotSent` mean the frame never left.
//! - `MUST` bound the pending map (`Multiplexer::State::Limits::MaxPending::Const`) and the
//!   reverse-RPC task set (`Multiplexer::State::Limits::MaxReverseTasks::Const`).
//! - `MUST` remove a registry entry only when it is still its own instance:
//!   `DeregisterIf` compares with `Arc::ptr_eq`.
//! - Activated when `LAND_VINE_STREAMING=1` and the `multiplexer` feature are
//!   on.
//!
//! ## Limits
//!
//! - Success from `Notify` means local queue acceptance, not peer receipt.
//! - Does not guarantee that a delivered `Cancel` stopped the remote work.
//!
//! ## Categories
//!
//! - `Core` groups `Codes`, `Multiplexer`, `Registry`, `RequestHandlerFn` and
//!   `Support`.
//! - `State` groups `Limits`, `Outcome` and `Pending`.
//!
//! Children are reached path-qualified as `Multiplexer::Core::<Child>` and
//! `Multiplexer::State::<Child>`; no re-export barrel is kept. The
//! `#[cfg(test)]` `Test` module stays private at this root.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Core;

pub mod State;

#[cfg(test)]
mod Test;
