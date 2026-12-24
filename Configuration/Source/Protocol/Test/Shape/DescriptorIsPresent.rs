//! # Vine::Protocol::Test::Shape::DescriptorIsPresent: the embedded descriptor is present

use super::super::super::Artifact::Const as Artifact;

#[test]
fn Fn() {
	assert!(!Artifact.is_empty());
}
