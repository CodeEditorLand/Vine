//! # Vine::Transfer::Stat::Test: the StatResponse Schema descriptor tests
//!
//! ## Contract
//!
//! - Exercises `Schema::StatResponse` (typed field, absent and obligation rows)
//!   and `Schema::Validate` against the compiled `Proto/Vine.proto` descriptor.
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

mod SchemaDescriptorValidates;

mod SizeIsBytesAndMtimeIsMilliseconds;

mod Support;
