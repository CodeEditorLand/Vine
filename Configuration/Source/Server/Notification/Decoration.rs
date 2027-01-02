//! # Vine::Server::Notification::UI::Decoration: editor decoration handlers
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

#[path = "Decoration/ApplyTextEdits.rs"]
pub mod ApplyTextEdits;

#[path = "Decoration/DecorationTypeLifecycle.rs"]
pub mod DecorationTypeLifecycle;

#[path = "Decoration/SetTextEditorDecorations.rs"]
pub mod SetTextEditorDecorations;
