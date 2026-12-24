//! # Vine::Transfer::Envelope::Test: envelope preflight tests
//!
//! ## Contract
//!
//! - Exercises `KindOf::Fn`, `ValidateMethod::Fn`, `ValidateWholeMessage::Fn`
//!   and `Validate::Fn` against the generated envelope.
//!
//! ## Limits
//!
//! - Unit tests only; they do not read the wire.
//!
//! Schema index: this file declares its test leaves and the shared
//! `Notification` helper, and holds no test of its own.

mod EveryArmIsRecognised;

mod MethodBoundariesAreOneAndOneTwentyEight;

mod MethodLengthIsMeasuredInBytes;

mod Support;

mod UnsetPayloadIsRefused;

mod ValidateReturnsTheMeasuredSize;

mod WholeMessageCountsTheEnvelopeOverhead;
