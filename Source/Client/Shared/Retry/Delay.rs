//! # Shared::Retry::Delay: the first retry delay
//!
//! ## What this is
//!
//! The base delay between retry attempts.
//!
//! ## What it refuses
//!
//! - An immediate retry storm: every attempt doubles from here.

use std::time::Duration;

pub const Const:u64 = 200;
