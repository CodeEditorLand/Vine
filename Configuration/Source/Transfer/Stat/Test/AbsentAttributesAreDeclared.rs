//! # Vine::Transfer::Stat::Test::AbsentAttributesAreDeclared: `creationTime`, symbolic links, and permissions are declared absent

/// `creationTime`, symbolic links, and permissions are declared absent.
#[test]
fn Fn() {
	let Absent = Schema::StatResponse.Absent;

	assert!(
		Absent
			.iter()
			.any(|Row| Row.Attribute == AbsentAttribute::Enum::CreationTime)
	);

	assert!(
		Absent
			.iter()
			.any(|Row| Row.Attribute == AbsentAttribute::Enum::LinkType)
	);

	assert!(
		Absent
			.iter()
			.any(|Row| Row.Attribute == AbsentAttribute::Enum::Permissions)
	);
}

use super::super::Schema::{self, AbsentAttribute};
