//! Flip the global Vine-client shutdown flag. Embedders call this
//! immediately before SIGKILL'ing the sidecar so any inflight notification
//! attempted after the kill window returns silently with `Ok(())` instead
//! of logging a `Connection refused` error.

use crate::Client::Shared;

/// Flip the global Vine-client shutdown flag. Embedders call this immediately
/// before SIGKILL'ing the sidecar so any infligh
pub fn Fn() { Shared::Shutdown::Store::Fn(true); }
