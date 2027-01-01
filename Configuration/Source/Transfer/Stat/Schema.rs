//! # Vine::Transfer::Stat::Schema: typed StatResponse Schema descriptor rows
//!
//! ## Contract
//!
//! - `WireField::Enum`: closed wire-name family (`IsFile`, `IsDirectory`,
//!   `Size`, `Mtime`); `As_Str` equals the `Proto/Vine.proto` field name.
//! - `Unit::Enum`: closed unit family (`Boolean`, `Bytes`, `Milliseconds`) with
//!   `Text` naming the unit and encoding.
//! - `AbsentAttribute::Enum`: closed family of attributes the wire cannot carry
//!   (`CreationTime`, `LinkType`, `Permissions`); `Obligation::Enum` is the
//!   closed consumer-duty family (`ReportAbsent`, `LinkIsNotFile`,
//!   `LargeSizeDecimalString`, `CombinedFileTypeThroughProvider`).
//! - `AbsentRow` and `ObligationRow` carry one typed row each (`Attribute`/
//!   `Text` and `Duty`/`Rule`).
//! - `Descriptor` carries one schema descriptor (`Name`, `Fields`, `Absent`,
//!   `Obligations`); `StatResponse` is the one typed `StatResponse` descriptor
//!   row owner. `Field::StatFieldRow` is the typed wire-field row type.
//! - `Validate(&Descriptor) -> Result<(), String>` refuses a missing, duplicate
//!   or reordered wire field, absent attribute or obligation and any empty
//!   semantic/unit/rule text.
//!
//! ## Limits
//!
//! - Static descriptor declaration and validation only: it neither builds a
//!   `Stat` DTO nor enforces the obligations at runtime.
//! - The wire field set is asserted against the compiled `Proto/Vine.proto`
//!   descriptor in tests; it does not read the wire at runtime.

// Closed StatResponse wire-field name family; labels match Proto/Vine.proto.
Common::Notice::Define_Closed_Module!(
	WireField,
	Default = IsFile,
	IsFile,
	IsDirectory,
	Size,
	Mtime
);

// Closed unit family for one StatResponse field.
Common::Notice::Define_Closed_Module!(
	Unit,
	Default = Boolean,
	Boolean,
	Bytes,
	Milliseconds
);

// Closed attributes the StatResponse wire cannot carry.
Common::Notice::Define_Closed_Module!(
	AbsentAttribute,
	Default = CreationTime,
	CreationTime,
	LinkType,
	Permissions
);

// Closed consumer duties for an absent value, link, large Size and file type.
Common::Notice::Define_Closed_Module!(
	Obligation,
	Default = ReportAbsent,
	ReportAbsent,
	LinkIsNotFile,
	LargeSizeDecimalString,
	CombinedFileTypeThroughProvider
);

impl Unit::Enum {
	/// Unit and encoding text for this field unit.
	pub const fn Text(self) -> &'static str {
		match self {
			Unit::Enum::Boolean => "bool",

			Unit::Enum::Bytes => "bytes (u64, exact)",

			Unit::Enum::Milliseconds => {
				"milliseconds since the Unix epoch (u64, exact)"
			},
		}
	}
}

/// One typed absent-attribute row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbsentRow {
	/// Closed absent-attribute kind.
	pub Attribute: AbsentAttribute::Enum,

	/// Human-readable absent-attribute declaration.
	pub Text: &'static str,
}

/// One typed consumer-obligation row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObligationRow {
	/// Closed obligation kind.
	pub Duty: Obligation::Enum,

	/// Human-readable consumer rule.
	pub Rule: &'static str,
}

/// The typed `StatResponse` Schema descriptor row group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
	/// Proto message name this descriptor describes.
	pub Name: &'static str,

	/// Ordered wire-field rows.
	pub Fields: &'static [StatFieldRow],

	/// Attributes the wire cannot carry.
	pub Absent: &'static [AbsentRow],

	/// Consumer obligations for the reply.
	pub Obligations: &'static [ObligationRow],
}

/// The one typed `StatResponse` Schema descriptor row owner.
pub const StatResponse: Descriptor = Descriptor {
	Name: "StatResponse",

	Fields: &[
		StatFieldRow {
			Wire: WireField::Enum::IsFile,

			Semantic: "fileType is a regular file",

			Unit: Unit::Enum::Boolean,
		},
		StatFieldRow {
			Wire: WireField::Enum::IsDirectory,

			Semantic: "fileType is a directory",

			Unit: Unit::Enum::Boolean,
		},
		StatFieldRow {
			Wire: WireField::Enum::Size,

			Semantic: "size",

			Unit: Unit::Enum::Bytes,
		},
		StatFieldRow {
			Wire: WireField::Enum::Mtime,

			Semantic: "modificationTime",

			Unit: Unit::Enum::Milliseconds,
		},
	],

	Absent: &[
		AbsentRow {
			Attribute: AbsentAttribute::Enum::CreationTime,

			Text: "creationTime (ctime)",
		},
		AbsentRow {
			Attribute: AbsentAttribute::Enum::LinkType,

			Text: "fileType: symbolic link and dangling link",
		},
		AbsentRow {
			Attribute: AbsentAttribute::Enum::Permissions,

			Text: "permissions",
		},
	],

	Obligations: &[
		ObligationRow {
			Duty: Obligation::Enum::ReportAbsent,

			Rule: "an absent attribute is reported absent, never zero or now()",
		},
		ObligationRow {
			Duty: Obligation::Enum::LinkIsNotFile,

			Rule: "a link is not reported as a regular file: IsFile and \
				IsDirectory may both be false",
		},
		ObligationRow {
			Duty: Obligation::Enum::LargeSizeDecimalString,

			Rule: "Size above 2^53-1 must cross a JavaScript boundary as a \
				decimal string",
		},
		ObligationRow {
			Duty: Obligation::Enum::CombinedFileTypeThroughProvider,

			Rule: "a combined native file type must be read through the \
				provider, not inferred from two bools",
		},
	],
};

/// Validate one `StatResponse` Schema descriptor: every closed wire field,
/// absent attribute and obligation appears once in order and no text is empty.
///
/// # Errors
///
/// Returns the first missing, duplicate, reordered or empty descriptor row.
pub fn Validate(Descriptor: &Descriptor) -> Result<(), String> {
	if Descriptor.Name.trim().is_empty() {
		return Err("descriptor name is empty".to_string());
	}

	if Descriptor.Fields.len() != WireField::ALL.len() {
		return Err(
			"descriptor must list every StatResponse wire field".to_string()
		);
	}

	for (Index, Row) in Descriptor.Fields.iter().enumerate() {
		if Row.Wire != WireField::ALL[Index] {
			return Err(format!(
				"field {} is missing, duplicated or out of order",
				Row.Wire.As_Str()
			));
		}

		if Row.Semantic.trim().is_empty() {
			return Err(format!(
				"field {} has no semantic meaning",
				Row.Wire.As_Str()
			));
		}

		if Row.Unit.Text().trim().is_empty() {
			return Err(format!("field {} has no unit", Row.Wire.As_Str()));
		}
	}

	if Descriptor.Absent.len() != AbsentAttribute::ALL.len() {
		return Err("descriptor must list every absent attribute".to_string());
	}

	for (Index, Row) in Descriptor.Absent.iter().enumerate() {
		if Row.Attribute != AbsentAttribute::ALL[Index] {
			return Err(format!(
				"absent attribute {} is missing, duplicated or out of order",
				Row.Attribute.As_Str()
			));
		}

		if Row.Text.trim().is_empty() {
			return Err(format!(
				"absent attribute {} has no text",
				Row.Attribute.As_Str()
			));
		}
	}

	if Descriptor.Obligations.len() != Obligation::ALL.len() {
		return Err("descriptor must list every obligation".to_string());
	}

	for (Index, Row) in Descriptor.Obligations.iter().enumerate() {
		if Row.Duty != Obligation::ALL[Index] {
			return Err(format!(
				"obligation {} is missing, duplicated or out of order",
				Row.Duty.As_Str()
			));
		}

		if Row.Rule.trim().is_empty() {
			return Err(format!(
				"obligation {} has no rule text",
				Row.Duty.As_Str()
			));
		}
	}

	Ok(())
}

use super::Field::StatFieldRow;
