#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

//! # Vine 🌿 — gRPC Protocol Layer for Land 🏞️
//!
//! Vine owns the gRPC IPC schema and runtime that connects the Land
//! elements:
//!
//! - **Mountain** (Tauri editor host) hosts the MountainService gRPC server;
//!   routes notifications from the extension host into Tauri's renderer.
//! - **Extension host** (Node.js) speaks Vine to invoke VS Code–shaped
//!   operations on Mountain.
//! - **Air** (background daemon) speaks Vine as a client to query Mountain for
//!   editor state when running indexing, update, or download tasks; also hosts
//!   its own AirService gRPC server on `[::1]:50053`.
//!
//! ## Architecture reference
//!
//! See the [Architecture documentation](https://github.com/Editor-Land/Land/blob/main/Element/Vine/Documentation/GitHub/Architecture.md)
//! for the full protocol specification, service definitions, message types,
//! and wire-format details.
//!
//! ## Module layout
//!
//! - [`DevLog`] — tag-gated, debug-only logging macro.
//! - [`Error`] — canonical [`VineError`](Error::VineError) variants and `From`
//!   conversions for `serde_json`, `tonic::transport`, `tonic::Status`,
//!   `http::uri::InvalidURI`, and `std::net::AddrParseError`.
//! - [`Generated`] — prost-built message types and tonic clients and servers
//!   produced from [`Proto/Vine.proto`](../Proto/Vine.proto) by `build.rs`.
//! - [`Host`] — the [`VineHost`](Host::VineHost) trait,
//!   [`IPCProvider`](Host::IPCProvider), and
//!   [`ApplicationStateAccess`](Host::ApplicationStateAccess) — the seam
//!   between Vine handlers and any embedder runtime.
//! - [`Client`] — client building blocks (cargo feature `client`).
//! - [`Server`] — server scaffolding and notification handler tree (cargo
//!   feature `server`).
//! - [`Multiplexer`] — bidirectional envelope multiplexer
//!   (OpenChannelFromMountain / OpenChannelFromSidecar per LAND-PATCH B7-S6
//!   P14.1; cargo feature `multiplexer`).
//!
//! ## Cargo features
//!
//! | Feature | Default | Pulls in |
//! | --- | :---: | --- |
//! | `client` | ✅ | `Source/Client/` — tonic-generated client stub wrappers + connection pool |
//! | `server` | ✅ | `Source/Server/` — bind helpers + notification handler tree |
//! | `multiplexer` | | bidirectional streaming envelope multiplexer |
//!
//! ## Port allocation
//!
//! - `50051` — Mountain Vine server (extension host ↔ Mountain)
//! - `50052` — extension host Vine server (Mountain → extension host callbacks)
//! - `50053` — Air Vine server (Mountain / external → Air)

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
