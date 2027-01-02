//! # Vine::Protocol::Query::Methods: flatten every service method
//!
//! ## Contract
//!
//! - `Fn(<Files>) -> Vec<(String, Protocol::Contract::Method::MethodRow)>`: every service and
//!   method in the set.
//!
//! ## Limits
//!
//! - Clones each method; order follows declaration order.

/// Every service and method in the set.
pub fn Fn(Files: &[File::FileRow]) -> Vec<(String, Method::MethodRow)> {
	let mut Out = Vec::new();

	for File in Files {
		for Service in &File.Body.Services {
			for Method in &Service.Body.Methods {
				Out.push((Service.Body.Name.clone(), Method.clone()));
			}
		}
	}

	Out
}

use crate::Protocol::Contract::{File, Method};
