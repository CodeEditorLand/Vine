//! # Vine::Library: gRPC protocol layer for Land
//!
//! ## Contract
//!
//! - Declares the module tree: `Template`, `Assembly`, `DevLog`, `Error`,
//!   `Generated`, `Host`, `Policy`, `Protocol`, `Transfer`, plus the
//!   feature-gated `Client` (`client`), `Server` (`server`), `Multiplexer`
//!   (`multiplexer`), `ProtocolGenerated` (`Protocol_Generated`, including
//!   `Configuration/Generated/Module.rs` written by `Maintain Codegen
//!   Protocol`) and `ProtocolService` (`Protocol_Generated`, the generated
//!   `vine.protocol.rs` bindings compiled from the Maintain-generated
//!   `Configuration/Generated/Protocol.proto` and the `ExtHostRPC` server trait
//!   impl scaffold).
//! - Declares the crate-root default constants: `ProtocolVersion`,
//!   `DefaultMaxMessageSize`, `DefaultRequestTimeoutMs`,
//!   `DefaultMountainAddress`, `DefaultCocoonAddress`, `DefaultAirAddress`. The
//!   size, timeout and address constants are views of `crate::Policy`.
//! - `MUST NOT` re-export: canonical paths live where the items are declared
//!   (`Vine::Error::{Result, VineError}`, `Vine::Host::{...}`).
//!
//! ## Limits
//!
//! - Feature-gated modules are absent when their feature is off.
//! - Does not enforce `ProtocolVersion` in this tree; no reader compares it.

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

/// The parser tree and the dispatch.
pub mod CLI;

#[macro_use]
pub mod DevLog;

pub mod Error;

pub mod Generated;

/// Maintain Codegen Protocol RPC handler rows (`Configuration/Generated/`):
/// `Module.rs` and `RPC.rs` written from the shared `ExtHostRPC/*` rows.
#[cfg(feature = "Protocol_Generated")]
#[path = "../Generated/Module.rs"]
pub mod ProtocolGenerated;

/// Generated gRPC bindings (`vine.protocol.rs` compiled from the
/// Maintain-generated `Configuration/Generated/Protocol.proto`) and the
/// `ExtHostRPC` server trait impl scaffold.
#[cfg(feature = "Protocol_Generated")]
pub mod ProtocolService;

pub mod Boundary;

pub mod Host;

pub mod Policy;

/// Route-aware gRPC transport and security policy (`LandRoute*` record).
pub mod Route;

pub mod Protocol;

pub mod Security;

pub mod Transfer;

#[cfg(feature = "client")]
pub mod Client;

#[cfg(feature = "server")]
pub mod Server;

#[cfg(feature = "multiplexer")]
pub mod Multiplexer;

/// Canonical Vine protocol version.
///
/// Declared for envelope versioning; no reader in this tree compares it.
pub const ProtocolVersion: u32 = 1;

/// Default maximum gRPC message size, in bytes (4 MB).
///
/// A view of [`crate::Policy::Transport::MaxMessageBytes::Const`], which is the
/// declaration.
pub const DefaultMaxMessageSize: usize =
	crate::Policy::Transport::MaxMessageBytes::Const;

/// Default request timeout, in milliseconds, used by the client when a caller
/// passes `0`. A view of [`crate::Policy::Transport::RequestTimeoutMs::Const`].
///
/// This is a default, not a ceiling: an explicit non-zero caller value is used
/// as given.
pub const DefaultRequestTimeoutMs: u64 =
	crate::Policy::Transport::RequestTimeoutMs::Const;

/// Default Mountain Vine server bind address.
pub const DefaultMountainAddress: &str =
	crate::Policy::Endpoint::MountainAddress::Const;

/// Default Extension Host Vine server bind address.
pub const DefaultCocoonAddress: &str =
	crate::Policy::Endpoint::CocoonAddress::Const;

/// Default Air Vine server bind address.
pub const DefaultAirAddress: &str = crate::Policy::Endpoint::AirAddress::Const;

// External consumers reach the canonical names via
// `Vine::Error::{Result, VineError}` and
// `Vine::Host::{VineHost, ApplicationStateAccess, RendererEmitter}` - the
// canonical paths live exactly where the items are declared, with no
// crate-root re-exports. The IPC provider contract is owned by Common at
// `Common::Workbench::IPC::Provider::IPCProviderTrait`.
