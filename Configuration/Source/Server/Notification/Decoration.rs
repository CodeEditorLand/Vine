//! # Vine::Server::Notification::Decoration: editor decoration handlers
//!
//! ## Contract
//!
//! - Declares the decoration and editor text handlers: `ApplyTextEdits`,
//!   `DecorationTypeLifecycle` and `SetTextEditorDecorations`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod ApplyTextEdits;

pub mod DecorationTypeLifecycle;

pub mod SetTextEditorDecorations;
