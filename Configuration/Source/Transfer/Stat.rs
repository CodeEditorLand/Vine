//! # Vine::Transfer::Stat: what `StatResponse` can and cannot carry
//!
//! ## Contract
//!
//! - `Field`: one wire field with its `Wire` name, `Semantic` meaning, and
//!   `Unit`.
//! - `Field: &[Field]`: maps the four `StatResponse` wire fields (`IsFile`,
//!   `IsDirectory`, `Size`, `Mtime`) to their semantic meaning and unit.
//! - `Absent: &[&str]`: lists semantic attributes the wire cannot carry
//!   (`creationTime`, link type, `permissions`).
//! - `Obligations: &[&str]`: states consumer obligations for absent values,
//!   link reporting, large `Size`, and combined native file type.
//! - `MUST` report an absent attribute as absent, never as zero or `now()`.
//! - `MUST NOT` change units: `Size` is bytes and `Mtime` is milliseconds.
//!
//! ## Limits
//!
//! - Declaration and test-only assertion; it does not build a `Stat` DTO or
//!   enforce obligations at runtime.
//! - The mapping is asserted against the compiled `Proto/Vine.proto` descriptor
//!   in tests; it does not read the wire at runtime.
//!
//! Because: Common's `Stat` DTO has fields the wire lacks, and treating similar
//! types as lossless is the defect this record prevents.

use crate::Protocol;

/// One wire field and what it means on the semantic side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {

	/// The field name as declared in `Proto/Vine.proto`.
	pub Wire:&'static str,

	/// The semantic attribute this field carries.
	pub Semantic:&'static str,

	/// The unit or encoding of the value.
	pub Unit:&'static str,
}

/// The four fields `StatResponse` declares.
pub const Field:&[Field] = &[
	Field { Semantic:"fileType is a regular file", Unit:"bool", Wire:"IsFile" },

	Field {

		Semantic:"fileType is a directory",

		Unit:"bool",

		Wire:"IsDirectory",
	},

	Field { Semantic:"size", Unit:"bytes (u64, exact)", Wire:"Size" },

	Field {

		Semantic:"modificationTime",

		Unit:"milliseconds since the Unix epoch (u64, exact)",

		Wire:"Mtime",
	},
];

/// Semantic attributes the typed reply cannot carry.
pub const Absent:&[&str] = &[
	"creationTime (ctime)",

	"fileType: symbolic link and dangling link",

	"permissions",
];

/// Obligations a consumer must honour when reading the reply.
pub const Obligations:&[&str] = &[
	"an absent attribute is reported absent, never zero or now()",

	"a link is not reported as a regular file: IsFile and IsDirectory may \
	 both be false",
	"Size above 2^53-1 must cross a JavaScript boundary as a decimal string",

	"a combined native file type must be read through the provider, not \
	 inferred from two bools",
];

#[cfg(test)]
mod Tests {
	use super::*;

	fn StatField() -> Vec<Protocol::Field> {
		Protocol::Messages(&Protocol::Files())
			.into_iter()
			.find(|Message| Message.Name == "StatResponse")
			.expect("StatResponse is declared")
			.Field
	}

	/// The record lists each `StatResponse` wire field exactly once in order.
	#[test]
	fn RecordCoversEveryWireFieldExactlyOnce() {
		let Wire:Vec<String> =
			StatField().iter().map(|Item| Item.Name.clone()).collect();

		let Recorded:Vec<String> =
			Field.iter().map(|Item| Item.Wire.to_string()).collect();

		assert_eq!(Wire, Recorded);
	}

	/// Every recorded field carries a non-empty semantic meaning and unit.
	#[test]
	fn EveryFieldHasASemanticMeaningAndUnit() {
		for Item in Field {
			assert!(!Item.Semantic.is_empty(), "{}", Item.Wire);

			assert!(!Item.Unit.is_empty(), "{}", Item.Wire);
		}
	}

	/// `creationTime`, symbolic links, and permissions are declared absent.
	#[test]
	fn AbsentAttributesAreDeclared() {
		assert!(Absent.iter().any(|Name| Name.contains("creationTime")));

		assert!(Absent.iter().any(|Name| Name.contains("symbolic link")));

		assert!(Absent.iter().any(|Name| Name.contains("permissions")));
	}

	/// `Size` is measured in bytes and `Mtime` in milliseconds.
	#[test]
	fn SizeIsBytesAndMtimeIsMilliseconds() {
		assert!(
			Field
				.iter()
				.find(|Item| Item.Wire == "Size")
				.unwrap()
				.Unit
				.starts_with("bytes")
		);

		assert!(
			Field
				.iter()
				.find(|Item| Item.Wire == "Mtime")
				.unwrap()
				.Unit
				.starts_with("milliseconds")
		);
	}

	/// The obligations forbid fabricating absent values and misreporting links.
	#[test]
	fn NoFabricationIsDeclared() {
		assert!(Obligations.iter().any(|Rule| Rule.contains("never zero")));

		assert!(
			Obligations
				.iter()
				.any(|Rule| Rule.contains("not reported as a regular file"))
		);
	}
}
