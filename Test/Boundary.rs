//! # Vine::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Common::Boundary_Helper_Tests!(Vine)`: the shared boundary helper tests
//!   from `Common::Boundary` (`Boundary::Scan::Scan_Text::Fn`,
//!   `Boundary::Scan::Deps_Of::Fn`, `Boundary::Scan::Facades_Of::Fn`).
//! - `Current_Tree_Reports_Boundary_State`: proves the live Vine tree has no
//!   forbidden references, research files, forbidden dependencies, local
//!   ledgers or facades, the generated tree equals its `.Water_Emit.json`
//!   manifest with every file marked generated, `README.md` declares the
//!   Product plane, every generated `RPC.rs` handler row is a `ProductTile` in
//!   Water `RouteState.json`, no `ExtHostRPC/*` `ProductTile` is missing from
//!   the generated rows, the generated contract agrees (`RPC.rs` shape rows ↔
//!   `Water.proto` `rpc` entries, 0 mismatches), and `Summary::Struct::Passed`
//!   / `Check::Fn` are true.
//! - `DebugLifecycle_Strips_Debug_Prefix`: `Server/Notification/Misc/
//!   DebugLifecycle.rs` validates the `debug.` prefix with `strip_prefix` and
//!   returns without emitting or fanning back when the prefix is absent.
//!
//! ## Limits
//!
//! - The live test asserts the documented current state (172 generated rows,
//!   172 shape-level `rpc` entries (per-method rpcs pruned) entries from
//!   `Protocol.json` `shapeMethods`; `ExtHostChatAgentsShape2`'s 22 methods are
//!   excluded because the shape is unobservable). Update `Proto_Rpcs` here when
//!   Water Emit's row/method set changes.
//! - Does not read the Water route partition or schema ledgers; only the switch
//!   ledger and the generated tree.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

Common::Boundary_Helper_Tests!(Vine);

#[path = "Boundary/Current_Tree_Reports_Boundary_State.rs"]
mod Current_Tree_Reports_Boundary_State;
#[path = "Boundary/DebugLifecycle_Strips_Debug_Prefix.rs"]
mod DebugLifecycle_Strips_Debug_Prefix;
