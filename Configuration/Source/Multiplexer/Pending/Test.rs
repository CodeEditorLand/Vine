//! # Vine::Multiplexer::Pending::Test: pending-map tests
//!
//! ## Contract
//!
//! - Exercises `New`, `TryInsert`, `Remove`, `FailAll`, `Len` and the `Lease`
//!   drop cleanup.
//!
//! ## Limits
//!
//! - Unit tests only.
//!
//! Schema index: this file declares its test leaves and the shared `Response`
//! helper, and holds no test of its own.

mod AResponseCanBeDeliveredThroughTheLease;

mod DroppingTheReceiverDoesNotLeakTheSlot;

mod FailAllWakesEveryWaiterWithTheError;

mod InsertAndRemoveReleasesTheSlot;

mod RemovingAnUnknownIdentifierIsANoOp;

mod Support;

mod TheBudgetIsAHardCeiling;
