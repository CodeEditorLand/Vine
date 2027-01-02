//! # Vine::Multiplexer::State::Pending::Test: pending-map tests
//!
//! ## Contract
//!
//! - Exercises `New`, `TryInsert` (including duplicate refusal), `Remove`,
//!   `FailAll`, `Len` and the `Lease` drop cleanup.
//!
//! ## Limits
//!
//! - Unit tests only.
//!
//! Schema index: this file declares its test leaves and the shared `Response`
//! helper, and holds no test of its own.

#[path = "Test/AResponseCanBeDeliveredThroughTheLease.rs"]
mod AResponseCanBeDeliveredThroughTheLease;

#[path = "Test/DroppingTheReceiverDoesNotLeakTheSlot.rs"]
mod DroppingTheReceiverDoesNotLeakTheSlot;

#[path = "Test/DuplicateIdentifierIsRefusedWithoutReplacingTheLiveEntry.rs"]
mod DuplicateIdentifierIsRefusedWithoutReplacingTheLiveEntry;

#[path = "Test/FailAllWakesEveryWaiterWithTheError.rs"]
mod FailAllWakesEveryWaiterWithTheError;

#[path = "Test/InsertAndRemoveReleasesTheSlot.rs"]
mod InsertAndRemoveReleasesTheSlot;

#[path = "Test/RemovingAnUnknownIdentifierIsANoOp.rs"]
mod RemovingAnUnknownIdentifierIsANoOp;

#[path = "Test/Support.rs"]
mod Support;

#[path = "Test/TheBudgetIsAHardCeiling.rs"]
mod TheBudgetIsAHardCeiling;
