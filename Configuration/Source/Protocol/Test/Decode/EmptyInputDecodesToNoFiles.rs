//! # Vine::Protocol::Test::Decode::EmptyInputDecodesToNoFiles: empty input decodes to no files

use super::super::super::Decode::ParseSet::Fn as ParseSet;

#[test]
fn Fn() {
	assert!(ParseSet(&[]).is_empty());
}
