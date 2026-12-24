//! # Route::EnvLock: serializes the env-mutating route tests

use std::sync::Mutex;

/// Every env-mutating route test holds this lock.
pub(super) static ENV_LOCK:Mutex<()> = Mutex::new(());
