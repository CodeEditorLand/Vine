//! # Vine::Protocol::Test: the compiled descriptor tests
//!
//! ## Contract
//!
//! - Exercises `Artifact::Const`, `Decode::ParseSet::Fn`,
//!   `Query::Files::Fn`, `Query::Messages::Fn`, `Query::Methods::Fn` and
//!   `Contract::Field::TypeName`.
//!
//! ## Limits
//!
//! - Unit tests only; they read the embedded descriptor, not the wire.
//!
//! Schema index: this file declares the semantic category routers `Decode`,
//! `Fields`, `Methods` and `Shape`, plus `Support`, and holds no test of its
//! own.

mod Decode;

mod Fields;

mod Methods;

mod Shape;

mod Support;
