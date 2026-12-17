//! # Transfer::Stat: what `StatResponse` can and cannot carry
//!
//! ## What this is
//!
//! The field/unit/loss record for the typed `FileSystem.Stat` reply. Every wire
//! field is mapped to its semantic meaning and unit; every semantic attribute
//! the wire cannot carry is listed as absent.
//!
//! ## Why it exists
//!
//! Common's `Stat` DTO has `fileType`, `creationTime`, `modificationTime`,
//! `size` and `permissions`; Mountain's native layer produces a link bit and a
//! creation time; the wire has four fields and no permission, creation-time or
//! link representation. Treating similar types as lossless is the defect this
//! record prevents. It is a declaration, not a second DTO: the mapping is
//! asserted against the compiled descriptor in the tests below.
//!
//! ## What it refuses
//!
//! - A fabricated value: an absent attribute must be reported absent, never
//!   filled with zero or with the current wall clock.
//! - A silent unit change: `Size` is bytes, `Mtime` is milliseconds.

use crate::Protocol::Descriptor;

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
pub const Fields:&[Field] = &[
	Field { Wire:"IsFile", Semantic:"fileType is a regular file", Unit:"bool" },

	Field {

		Wire:"IsDirectory",

		Semantic:"fileType is a directory",

		Unit:"bool",
	},

	Field { Wire:"Size", Semantic:"size", Unit:"bytes (u64, exact)" },

	Field {

		Wire:"Mtime",

		Semantic:"modificationTime",

		Unit:"milliseconds since the Unix epoch (u64, exact)",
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

	fn StatFields() -> Vec<Descriptor::Field> {
		Descriptor::Messages(&Descriptor::Files())
			.into_iter()
			.find(|Message| Message.Name == "StatResponse")
			.expect("StatResponse is declared")
			.Fields
	}

	#[test]
	fn RecordCoversEveryWireFieldExactlyOnce() {
		let Wire:Vec<String> =
			StatFields().iter().map(|Field| Field.Name.clone()).collect();

		let Recorded:Vec<String> =
			Fields.iter().map(|Field| Field.Wire.to_string()).collect();

		assert_eq!(Wire, Recorded);
	}

	#[test]
	fn EveryFieldHasASemanticMeaningAndUnit() {
		for Field in Fields {
			assert!(!Field.Semantic.is_empty(), "{}", Field.Wire);

			assert!(!Field.Unit.is_empty(), "{}", Field.Wire);
		}
	}

	#[test]
	fn AbsentAttributesAreDeclared() {
		assert!(Absent.iter().any(|Name| Name.contains("creationTime")));

		assert!(Absent.iter().any(|Name| Name.contains("symbolic link")));

		assert!(Absent.iter().any(|Name| Name.contains("permissions")));
	}

	#[test]
	fn SizeIsBytesAndMtimeIsMilliseconds() {
		let Size = Fields.iter().find(|Field| Field.Wire == "Size").unwrap();

		let Mtime = Fields.iter().find(|Field| Field.Wire == "Mtime").unwrap();

		assert!(Size.Unit.starts_with("bytes"));

		assert!(Mtime.Unit.starts_with("milliseconds"));
	}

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
