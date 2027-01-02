//! # Vine::Route::Environment::Table::Routes: every named route and its policy derived from the one canonical Common table
//!
//! ## Contract
//!
//! - `Const: &[(&str, Route::Security::Policy::RoutePolicy)]`: every named route and its policy
//!   row, derived at compile time from the single authored
//!   `Common::Domain::Route::Routes` table (52 numbered/variant rows + 35 named
//!   rows = 87 rows in canonical order).
//!
//! ## Limits
//!
//! - A derived view only: route identities, shapes, policies and statuses are
//!   owned by `Common::Domain::Route::Routes`; no row is authored here.

/// Every named route and its policy row, derived from the canonical Common
/// route table.
pub const Const: &[(&str, Policy::RoutePolicy)] = &Build();

const fn Policy_Of(
	Policy: Common::Domain::Route::Routes::PolicyKind::Enum,
) -> Policy::RoutePolicy {
	match Policy {
		Common::Domain::Route::Routes::PolicyKind::Enum::Disabled => {
			Policy::RoutePolicy {
				Transport: Transport::RouteTransport::Disabled,

				RequireToken: true,

				TLS: TLS::RouteTLS::Optional,

				LoopbackOnly: true,
			}
		},

		Common::Domain::Route::Routes::PolicyKind::Enum::Loopback => {
			Policy::RoutePolicy {
				Transport: Transport::RouteTransport::Loopback,

				RequireToken: true,

				TLS: TLS::RouteTLS::Optional,

				LoopbackOnly: true,
			}
		},

		Common::Domain::Route::Routes::PolicyKind::Enum::Bridge => {
			Policy::RoutePolicy {
				Transport: Transport::RouteTransport::Bridge,

				RequireToken: true,

				TLS: TLS::RouteTLS::Optional,

				LoopbackOnly: true,
			}
		},

		Common::Domain::Route::Routes::PolicyKind::Enum::Remote => {
			Policy::RoutePolicy {
				Transport: Transport::RouteTransport::Remote,

				RequireToken: true,

				TLS: TLS::RouteTLS::Required,

				LoopbackOnly: false,
			}
		},
	}
}

const fn Build() -> [(&'static str, Policy::RoutePolicy); 87] {
	let mut Rows: [(&'static str, Policy::RoutePolicy); 87] = [(
		"",
		Policy::RoutePolicy {
			Transport: Transport::RouteTransport::Disabled,
			RequireToken: true,
			TLS: TLS::RouteTLS::Optional,
			LoopbackOnly: true,
		},
	); 87];

	let mut Index = 0usize;

	while Index < Common::Domain::Route::Routes::Const::Const.len() {
		let Row = Common::Domain::Route::Routes::Const::Const[Index];

		Rows[Index] = (Row.ID, Policy_Of(Row.Policy));

		Index += 1;
	}

	let mut Named = 0usize;

	while Named < Common::Domain::Route::Routes::Named_Rows::Const.len() {
		let Row = Common::Domain::Route::Routes::Named_Rows::Const[Named];

		Rows[52 + Named] = (Row.Name, Policy_Of(Row.Policy));

		Named += 1;
	}

	Rows
}

use super::super::super::Security::{Policy, TLS, Transport};
