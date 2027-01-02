//! # Vine::Server::Notification::Actions::Language: language provider handlers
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

#[path = "Language/RegisterLanguageProvider.rs"]
pub mod RegisterLanguageProvider;

#[path = "Language/SetLanguageConfiguration.rs"]
pub mod SetLanguageConfiguration;
