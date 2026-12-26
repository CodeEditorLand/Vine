//! # Route::Policy_Label: stable label for one policy transport

/// Stable label for one policy transport, matching Cocoon's constant names.
pub(super) fn Fn(Policy:&Policy) -> &'static str {

	match Policy.Transport {
		Transport::Disabled => "DisabledPolicy",

		Transport::Loopback => "LoopbackPolicy",

		Transport::Bridge => "BridgePolicy",

		Transport::Remote => "RemotePolicy",
	}
}

use Vine::Route::{Policy::Struct as Policy, Transport::Enum as Transport};
