//! # Vine::Transfer::Stat::Test::SchemaDescriptorValidates: the typed StatResponse descriptor validates and refuses an incomplete descriptor

/// The typed `StatResponse` descriptor validates and refuses an incomplete one.
#[test]
fn Fn() {
	assert!(Schema::Validate(&Schema::StatResponse).is_ok());

	let Broken = Schema::Descriptor {
		Name: "StatResponse",

		Fields: &[],

		Absent: &[],

		Obligations: &[],
	};

	assert!(Schema::Validate(&Broken).is_err());
}

use super::super::Schema;
