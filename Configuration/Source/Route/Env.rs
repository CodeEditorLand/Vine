//! # Vine::Route::Env: the flat route environment names
//!
//! ## Contract
//!
//! - Declares `EnvRoute`, `EnvProfile`, `EnvShell`, `EnvWorkbench`,
//!   `EnvExtensionHost`, `EnvTransport`, `EnvCompile` and `DefaultRoute`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the names.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DefaultRoute;

pub mod EnvCompile;

pub mod EnvExtensionHost;

pub mod EnvProfile;

pub mod EnvRoute;

pub mod EnvShell;

pub mod EnvTransport;

pub mod EnvWorkbench;
