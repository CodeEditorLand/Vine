//! # Vine::Security::Test::Support::TLSEnvLock: serializes the TLS environment tests

use std::sync::Mutex;

/// Serializes the TLS environment tests: the variables are process-wide.
pub(crate) static TLS_ENV_LOCK:Mutex<()> = Mutex::new(());
