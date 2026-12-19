//! # Vine::Library: gRPC protocol layer for Land
//!
//! ## What this is
//!
//! Vine owns the gRPC IPC schema and runtime connecting the Elements: Mountain
//! hosts the Vine server on 50051, the extension host (Cocoon) on 50052, Air on
//! 50053; declares `Template`, `Assembly`, `DevLog`, `Error`, `Generated`
//! (prost/tonic output from `Proto/Vine.proto`), `Host` (the `VineHost` seam),
//! `Client`, `Server` and `Multiplexer`, gated by the `client`, `server` and
//! `multiplexer` cargo features.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; feature-gated modules are
//!   absent when their feature is off.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

#[macro_use]
pub mod Template;

pub mod Assembly;

#[macro_use]
pub mod DevLog;

pub mod Error;

pub mod Generated;

pub mod Host;

pub mod Policy;

pub mod Protocol;

pub mod Transfer;

#[cfg(feature = "client")]
pub mod Client;

#[cfg(feature = "server")]
pub mod Server;

#[cfg(feature = "multiplexer")]
pub mod Multiplexer;

/// Canonical Vine protocol version. Sent on every gRPC envelope; receivers
/// reject mismatched versions early in the dispatch path.
pub const ProtocolVersion:u32 = 1;

/// Default maximum gRPC message size, in bytes (4 MB).
///
/// A view of [`crate::Policy::MaxMessageBytes`], which is the declaration.
pub const DefaultMaxMessageSize:usize = crate::Policy::MaxMessageBytes;

/// Default request timeout, in milliseconds, applied to every
/// `SendRequestToSideCar` invocation that does not pass an explicit
/// override. A view of [`crate::Policy::RequestTimeoutMs`].
///
/// This is a default, not a ceiling: an explicit non-zero caller value is used
/// as given.
pub const DefaultRequestTimeoutMs:u64 = crate::Policy::RequestTimeoutMs;

/// Default Mountain Vine server bind address.
pub const DefaultMountainAddress:&str = crate::Policy::MountainAddress;

/// Default Extension Host Vine server bind address.
pub const DefaultCocoonAddress:&str = crate::Policy::CocoonAddress;

/// Default Air Vine server bind address.
pub const DefaultAirAddress:&str = crate::Policy::AirAddress;

// External consumers reach the canonical names via
// `::Vine::Error::{Result, VineError}` and
// `::Vine::Host::{VineHost, IPCProvider, ApplicationStateAccess}` - the
// canonical paths live exactly where the items are declared, with no
// crate-root re-exports.
