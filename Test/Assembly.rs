//! # Vine::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Vine, "Vine")`: generates the test
//!   suite for `Vine::Assembly`; `Assembly::Graph` must fold and validate, and
//!   the declaration must pass `Check` with every material carrying an address.
//! - Refuses a graph that fails to fold or a declaration with an unaddressed
//!   material: the generated test fails (mechanism: generated assertions).
//!
//! ## Limits
//!
//! - Does not test runtime gRPC behaviour; only the assembly declaration and
//!   its graph.
//! - Nothing else at this level: macro invocation; the generated tests are
//!   owned by `Compositional::Element_Assembly_Test!`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

Compositional::Element_Assembly_Test!(Vine, "Vine");
