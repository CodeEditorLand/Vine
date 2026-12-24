//! # Vine::Server::Notification::Language: language provider handlers
//!
//! ## Contract
//!
//! - Declares the language handlers: `RegisterLanguageProvider` and
//!   `SetLanguageConfiguration`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod RegisterLanguageProvider;

pub mod SetLanguageConfiguration;
