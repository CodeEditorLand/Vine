//! # Shared::Shutdown: the process-wide shutdown flag
//!
//! ## What this is
//!
//! Set once the embedder has issued `$shutdown` (or been killed); after that
//! every `SendNotification` and `SendRequest` short-circuits.
//!
//! ## What it refuses
//!
//! - A blocked send after shutdown: `Store` and `Load` are the only access, and
//!   the send paths read `Const` before touching the wire.

use std::sync::atomic::AtomicBool;

pub static Const:AtomicBool = AtomicBool::new(false);

pub mod Load;

pub mod Store;
