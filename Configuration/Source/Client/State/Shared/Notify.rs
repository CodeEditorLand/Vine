//! # Client::State::Shared::Notify: the connection-ready notifiers
//!
//! ## Contract
//!
//! - `Const: OnceLock<BBTreeMap<String, Arc<Notify>>>`: lazily holds one
//!   notifier per sidecar; `Get::Fn` creates it on first use and `Fire::Fn`
//!   wakes waiters.
//! - `MUST NOT` require polling: `Get::Fn` hands back an `Arc<Notify>` a caller
//!   can await.
//!
//! ## Limits
//!
//! - Does not store a fire: `notify_waiters` wakes only waiters already
//!   registered on that `Notify`, so a later waiter is not woken.

/// One lazily created notifier per sidecar identifier.
pub(crate) static Const:OnceLock<BBTreeMap<String, Arc<Notify>>> =
	OnceLock::new();

pub mod Fire;

pub mod Get;

use std::sync::{Arc, OnceLock};

use bbtree::BBTreeMap;

use tokio::sync::Notify;
