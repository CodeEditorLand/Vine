//! # Integration::EnvLock: serializes the TLS env tests

/// Every TLS env test holds this lock.
pub(super) static ENV_LOCK: Mutex<()> = Mutex::new(());

use std::sync::Mutex;
