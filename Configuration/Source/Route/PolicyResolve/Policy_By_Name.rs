//! # Vine::Route::PolicyResolve::Policy_By_Name: named policy row
//!
//! ## Contract
//!
//! - `Fn(Name) -> Option<Policy::Struct>`: the policy row for a named route, if
//!   the table declares one.
//!
//! ## Limits
//!
//! - Looks up `Table::Routes::Const` only.

use super::super::Policy;

use super::super::super::Environment::Table::Routes;

/// The policy row for a named route, if the table declares one.
pub fn Fn(Name:&str) -> Option<Policy::Struct> {
	Routes::Const
		.iter()
		.find(|(Each, _)| *Each == Name)
		.map(|(_, Policy)| *Policy)
}
