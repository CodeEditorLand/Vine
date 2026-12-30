//! # Vine::Transfer::Stat::Obligations: consumer duties for the reply
//!
//! ## Contract
//!
//! - `Const: &[&str]`: consumer obligations for absent values, link reporting,
//!   large `Size`, and combined native file type.
//!
//! ## Limits
//!
//! - A declaration only; it does not enforce obligations at runtime.

/// Obligations a consumer must honour when reading the reply.
pub const Const:&[&str] = &[
	"an absent attribute is reported absent, never zero or now()",

	"a link is not reported as a regular file: IsFile and IsDirectory may \
	 both be false",
	"Size above 2^53-1 must cross a JavaScript boundary as a decimal string",

	"a combined native file type must be read through the provider, not \
	 inferred from two bools",
];
