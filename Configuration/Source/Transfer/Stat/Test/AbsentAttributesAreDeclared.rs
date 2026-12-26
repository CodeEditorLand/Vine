//! # Vine::Transfer::Stat::Test::AbsentAttributesAreDeclared: `creationTime`, symbolic links, and permissions are declared absent

/// `creationTime`, symbolic links, and permissions are declared absent.
#[test]
fn Fn() {

	assert!(Absent::Const.iter().any(|Name| Name.contains("creationTime")));

	assert!(Absent::Const.iter().any(|Name| Name.contains("symbolic link")));

	assert!(Absent::Const.iter().any(|Name| Name.contains("permissions")));
}

use super::super::Absent;
