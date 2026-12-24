//! # Vine::Transfer::Stat::Test: the StatResponse record tests
//!
//! ## Contract
//!
//! - Exercises `Field::Const`, `Field::Struct`, `Absent::Const` and
//!   `Obligations::Const` against the compiled descriptor.
//!
//! ## Limits
//!
//! - Unit tests only; they do not read the wire at runtime.
//!
//! Schema index: this file declares its test leaves and the shared `StatField`
//! helper, and holds no test of its own.

mod AbsentAttributesAreDeclared;

mod EveryFieldHasASemanticMeaningAndUnit;

mod NoFabricationIsDeclared;

mod RecordCoversEveryWireFieldExactlyOnce;

mod SizeIsBytesAndMtimeIsMilliseconds;

mod Support;
