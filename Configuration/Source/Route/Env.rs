//! # Vine::Route::Environment::Env: the flat route environment names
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

#[path = "Env/DefaultRoute.rs"]
pub mod DefaultRoute;

#[path = "Env/EnvCompile.rs"]
pub mod EnvCompile;

#[path = "Env/EnvExtensionHost.rs"]
pub mod EnvExtensionHost;

#[path = "Env/EnvProfile.rs"]
pub mod EnvProfile;

#[path = "Env/EnvRoute.rs"]
pub mod EnvRoute;

#[path = "Env/EnvShell.rs"]
pub mod EnvShell;

#[path = "Env/EnvTransport.rs"]
pub mod EnvTransport;

#[path = "Env/EnvWorkbench.rs"]
pub mod EnvWorkbench;
