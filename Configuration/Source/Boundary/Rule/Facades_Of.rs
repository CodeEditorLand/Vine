//! # Vine::Boundary::Rule::Facades_Of: plane-crossing facade scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>`: `pub use` facade lines found in
//!   product source; a facade crossing a plane is refused.
//!
//! ## Limits
//!
//! - Parses Rust with `syn` through `Common::Boundary::Facades_Of` (not text
//!   scanning).

/// `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text: &str) -> Vec<(usize, String)> {
	Common::Boundary::Facades_Of(Text)
}
