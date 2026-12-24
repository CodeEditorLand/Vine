//! # Vine::Protocol::Test::Decode::TruncatedInputStopsInsteadOfPanicking: a truncated descriptor stops instead of panicking

use super::super::super::Artifact::Const as Artifact;

use super::super::super::Decode::ParseSet::Fn as ParseSet;

#[test]
fn Fn() {
	// A truncated descriptor may decode fewer files; it must never panic
	// and must never produce a file it could not read.
	assert!(ParseSet(&Artifact[..Artifact.len() / 2]).len() <= 1);
}
