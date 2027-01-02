//! # Vine::Boundary::Scan::Facades_Of: plane-crossing facade scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>`: `pub use` facade lines found in
//!   product source; delegates to `Rule::Facades_Of::Fn`.
//!
//! ## Limits
//!
//! - Parses Rust with `syn` (delegates to `Rule::Facades_Of::Fn`; not text
//!   scanning).

/// `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text: &str) -> Vec<(usize, String)> {
	crate::Boundary::Rule::Facades_Of::Fn(Text)
}
