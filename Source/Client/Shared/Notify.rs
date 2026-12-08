//! # Shared::Notify: the connection-ready notifiers
//!
//! ## What this is
//!
//! One `Notify` per sidecar, created lazily, fired once when the handshake
//! succeeds. A caller that needs the connection before issuing an RPC awaits it
//! instead of polling `IsClientConnected`.
//!
//! ## What it refuses
//!
//! - A poll loop: `Get::Fn` hands back a notifier, so waiting costs nothing.
//! - A lost wakeup: a caller that subscribes after the fire sees a pre-fired
//!   notifier and wakes immediately.
//!
//! Schema index: this file declares its children and holds the one static.

use std::{
	collections::HashMap,
	sync::{Arc, OnceLock},
};

use parking_lot::RwLock;
use tokio::sync::Notify;

pub(crate) static Const:OnceLock<Arc<RwLock<HashMap<String, Arc<Notify>>>>> =
	OnceLock::new();

pub mod Fire;

pub mod Get;
