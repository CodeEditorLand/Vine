//! # Vine::Test::ProtocolService: generated dispatch consumes the handler rows
//!
//! ## Contract
//!
//! Each test is one leaf under `Test/ProtocolService/` with `Fn` as the test
//! function.
//!
//! - `Outcome_Matches_Provider_Model`: proves `Outcome` returns `""` for
//!   `Discard`, `Relay:<Surface>`, `Native:<Surface>` and
//!   `Passthrough:<Surface>` for anything else (the
//!   `Parity::Replay::Replay_One` model).
//! - `Route_Unknown_Surface_Is_Not_Found`: proves `Route` returns
//!   `Status::not_found` naming the surface when no generated row exists.
//! - `Route_Generated_Row_Returns_Provider_Outcome`: proves a generated row
//!   routes to its provider outcome with an empty payload.
//! - `Route_Refuses_Surface_Mismatch`: proves `Route` answers
//!   `Status::invalid_argument` naming `Surface_Mismatch:<Method>:<Claimed>`
//!   when the request claims another non-empty surface.
//! - `Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2`: proves a
//!   second generated trait method (the last added shape) dispatches through
//!   `Route` to its row outcome.
//! - `Generated_Trait_Methods_Dispatch_To_Rows`: proves the distinct
//!   `Protocol.proto` shape-level rpc surfaces (a `<Shape>` rpc keys to
//!   `ExtHostRPC/<Shape>`; per-method rpcs are pruned) equal the generated
//!   `RPC.rs` rows and each routes to that row's provider outcome, and that a
//!   trait method compiled from the generated dispatch impl answers through
//!   `Route`.
//!
//! ## Limits
//!
//! - Requires `Protocol_Generated`; compiled out of the default feature set.
//! - Asserts the current provider model only: every row is `Passthrough` today,
//!   so the trait call asserts `Passthrough:<Surface>`; it follows the row
//!   provider once the typed protocol policy promotes concrete providers.

#![cfg(feature = "Protocol_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "ProtocolService/Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2.rs"]
mod Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2;
#[path = "ProtocolService/Generated_Trait_Methods_Dispatch_To_Rows.rs"]
mod Generated_Trait_Methods_Dispatch_To_Rows;
#[path = "ProtocolService/Outcome_Matches_Provider_Model.rs"]
mod Outcome_Matches_Provider_Model;
#[path = "ProtocolService/Route_Generated_Row_Returns_Provider_Outcome.rs"]
mod Route_Generated_Row_Returns_Provider_Outcome;
#[path = "ProtocolService/Route_Refuses_Surface_Mismatch.rs"]
mod Route_Refuses_Surface_Mismatch;
#[path = "ProtocolService/Route_Unknown_Surface_Is_Not_Found.rs"]
mod Route_Unknown_Surface_Is_Not_Found;
