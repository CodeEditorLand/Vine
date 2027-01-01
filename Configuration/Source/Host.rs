//! # Vine::Host: the embedder-facing seam
//!
//! ## Contract
//!
//! - `VineHost::HostVineHost`: the trait embedders (Mountain, Air,
//!   extension-host clients) implement so Vine's notification handlers can
//!   reach application state
//!   (`ApplicationStateAccess::HostApplicationStateAccess`), emit renderer
//!   events (`RendererEmitter::HostRendererEmitter`) and re-enter the IPC bus
//!   through the shared `Common::Workbench::IPC::Provider::IPCProviderTrait`;
//!   handlers take `&dyn VineHost::HostVineHost`.
//! - `MUST NOT` depend on any embedder crate: every method is infallible, and
//!   the embedder owns what its state exposes and what a renderer emit does.
//!
//! ## Limits
//!
//! - Nothing at this level: the trait's methods are infallible; embedders own
//!   what their state exposes and what a renderer emit does.
//!
//! Because: the three traits are one contract; splitting them would scatter
//! what any of them can express, and would leave the contract with no single
//! place to read it from. They stay in one module as three single-trait leaves.
//! The IPC provider contract is not duplicated here: it is owned by
//! `Common::Workbench::IPC::Provider::IPCProviderTrait`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApplicationStateAccess;

pub mod RendererEmitter;

pub mod VineHost;
