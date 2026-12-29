//! # Vine::Test::Gate: gate-chain structure test
//!
//! ## Contract
//!
//! Each test is one leaf under `Test/Gate/` with `Fn` as the test function;
//! `Manifest_Test_Names` is the shared manifest parser leaf.
//!
//! - `GateChainCoversEveryTestTarget`: reads `Cargo.toml` `[[test]]` entries
//!   and asserts `Test/Run.sh` runs `--test <Name>` for every one of them (plus
//!   `--features Protocol_Generated`, the multiplexer feature library tests,
//!   `--lib`, `cargo check -p Vine --offline` and the `--all-features` build),
//!   so a new test target or feature surface cannot silently escape the chain.
//! - `GateScriptIsAllowlisted`: asserts the chain script is named `Run.sh` (the
//!   repository `ShellAllowlist` only allows `Run.sh` and `prepublishOnly.sh`)
//!   and starts with `#!/usr/bin/env sh`.
//!
//! ## Limits
//!
//! - Does not execute the chain: it is a structural check; `sh Test/Run.sh`
//!   runs the targets, library tests and build.
//! - Reads the script and manifest as text; a reformat that still names every
//!   target keeps passing.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Gate/GateChainCoversEveryTestTarget.rs"]
mod GateChainCoversEveryTestTarget;
#[path = "Gate/GateScriptIsAllowlisted.rs"]
mod GateScriptIsAllowlisted;
#[path = "Gate/Manifest_Test_Names.rs"]
mod Manifest_Test_Names;
