//! # Vine::Boundary::Scan::Scan_Text: forbidden-token text scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines; delegates to `Rule::Scan_Text::Fn`.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.

/// Line-numbered hits of a forbidden token in code lines.
pub fn Fn(Text:&str) -> Vec<(usize, &'static str)> {

	crate::Boundary::Rule::Scan_Text::Fn(Text)
}
