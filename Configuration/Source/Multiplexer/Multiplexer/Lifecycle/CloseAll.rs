//! # Vine::Multiplexer::Core::Multiplexer::Lifecycle::CloseAll: close every instance
//!
//! ## Contract
//!
//! - `Fn()`: closes every registered multiplexer; used on process shutdown.
//!
//! ## Limits
//!
//! - Snapshots the registry before closing, so each instance is closed once.

impl MultiplexerMultiplexer {
	/// Close every registered multiplexer. Used on process shutdown.
	pub fn CloseAll() {
		let Instances: Vec<Arc<Self>> = Registry::Multiplexers::Const
			.range_cloned::<String, _>(..)
			.map(|(_, Instance)| Instance)
			.collect();

		for Instance in Instances {
			Instance.Close();
		}
	}
}

use std::sync::Arc;

use crate::Multiplexer::Core::Registry;
use super::super::MultiplexerMultiplexer;
