//! # Vine::Server::Notification: non-trivial notification handlers
//!
//! ## Contract
//!
//! - Declares the category map for extension host -> Mountain notification
//!   handlers with non-trivial logic (payload reshape, coalescers, multiple
//!   side effects, non-obvious sky-event mapping): `Support`, `Output`,
//!   `Progress`, `Webview`, `StatusBar`, `Decoration`, `Command`, `SCM`,
//!   `Language`, `Terminal` and `Misc`.
//! - Declares the `UI` category (`Decoration`, `Output`, `Progress`,
//!   `StatusBar`, `Webview`) and the `Actions` category (`Command`, `Language`,
//!   `Misc`, `SCM`, `Support`, `Terminal`); each category router declares its
//!   children from `Notification/<Child>.rs`.
//! - Public re-export contract: `pub use UI::*;`, `pub use Actions::*;`
//!   preserve every old path `Notification::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: it is a declaration file; each handler owns its own
//!   skip conditions.
//! - Pure relay atoms are not here; they live inline in the Mountain
//!   dispatcher.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod UI;

pub mod Actions;

pub use UI::*;

pub use Actions::*;
