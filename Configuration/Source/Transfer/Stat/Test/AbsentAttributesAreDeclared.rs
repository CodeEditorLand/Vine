//! # Vine::Transfer::Stat::Test::AbsentAttributesAreDeclared: `creationTime`, symbolic links, and permissions are declared absent

use super::super::Absent;

/// `creationTime`, symbolic links, and permissions are declared absent.
#[test]
fn Fn() {
	assert!(Absent::Const.iter().any(|Name| Name.contains("creationTime")));

	assert!(Absent::Const.iter().any(|Name| Name.contains("symbolic link")));

	assert!(Absent::Const.iter().any(|Name| Name.contains("permissions")));
}
