//! # Vine::Route::Security::PolicyResolve::Policy_By_Name: named policy row
//!
//! ## Contract
//!
//! - `Fn(Name) -> Option<Policy::RoutePolicy>`: the policy row for a named
//!   route, if the table declares one.
//!
//! ## Limits
//!
//! - Looks up `Route::Environment::Table::Routes::Const` only.

/// The policy row for a named route, if the table declares one.
pub fn Fn(Name: &str) -> Option<Policy::RoutePolicy> {
	Routes::Const
		.iter()
		.find(|(Each, _)| *Each == Name)
		.map(|(_, Policy)| *Policy)
}

use super::super::{super::Environment::Table::Routes, Policy};
