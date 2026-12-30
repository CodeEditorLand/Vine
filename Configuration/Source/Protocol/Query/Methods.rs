//! # Vine::Protocol::Query::Methods: flatten every service method
//!
//! ## Contract
//!
//! - `Fn(<Files>) -> Vec<(String, Method::Struct)>`: every service and method
//!   in the set.
//!
//! ## Limits
//!
//! - Clones each method; order follows declaration order.

/// Every service and method in the set.
pub fn Fn(Files:&[File::Struct]) -> Vec<(String, Method::Struct)> {

	let mut Out = Vec::new();

	for File in Files {
		for Service in &File.Services {
			for Method in &Service.Methods {
				Out.push((Service.Name.clone(), Method.clone()));
			}
		}
	}

	Out
}

use crate::Protocol::Contract::{File, Method};
