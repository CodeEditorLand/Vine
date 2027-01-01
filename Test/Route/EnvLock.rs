//! # Route::EnvLock: serializes the env-mutating route tests

/// Every env-mutating route test holds this lock.
pub(super) static ENV_LOCK: Mutex<()> = Mutex::new(());

use std::sync::Mutex;
