//! # Vine::Protocol::Test::Decode::EmptyInputDecodesToNoFiles: empty input decodes to no files

#[test]
fn Fn() {

	assert!(ParseSet(&[]).is_empty());
}

use super::super::super::Decode::ParseSet::Fn as ParseSet;
