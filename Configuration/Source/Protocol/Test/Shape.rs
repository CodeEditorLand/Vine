//! # Vine::Protocol::Test::Shape: descriptor package, service and count tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `DescriptorIsPresent`,
//!   `MethodCountsMatchTheSchema`, `PackageAndSyntaxAreVineProto3`,
//!   `ServicesAreTheThreeDeclared`,
//!   `TopLevelMessageAndEnumCountsAreRecorded`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod DescriptorIsPresent;

mod MethodCountsMatchTheSchema;

mod PackageAndSyntaxAreVineProto3;

mod ServicesAreTheThreeDeclared;

mod TopLevelMessageAndEnumCountsAreRecorded;
