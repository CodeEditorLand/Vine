//! # Vine::Protocol::Test::Support::Set: the decoded descriptor set

use super::super::super::Contract::File;

use super::super::super::Query::Files::Fn as Files;

pub(crate) fn Fn() -> Vec<File::Struct> { Files() }
