//! # Integration::EnvLock: serializes the TLS env tests

use std::sync::Mutex;

/// Every TLS env test holds this lock.
pub(super) static ENV_LOCK:Mutex<()> = Mutex::new(());
