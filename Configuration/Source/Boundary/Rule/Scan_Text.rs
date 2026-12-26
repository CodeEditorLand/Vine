//! # Vine::Boundary::Rule::Scan_Text: forbidden-token text scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines; `//` comments are not facts.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped.
pub fn Fn(Text:&str) -> Vec<(usize, &'static str)> {

	Common::Boundary::Scan_Text(Text)
}
