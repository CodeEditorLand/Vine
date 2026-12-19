//! # Vine::Server::Notification: non-trivial notification handlers
//!
//! ## Contract
//!
//! - Declares the module map for extension host -> Mountain notification
//!   handlers with non-trivial logic (payload reshape, coalescers, multiple
//!   side effects, non-obvious sky-event mapping).
//!
//! ## Limits
//!
//! - Nothing at this level: it is a declaration file; each handler owns its own
//!   skip conditions.
//! - Pure relay atoms are not here; they live inline in the Mountain
//!   dispatcher.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Support;

// --- Output: coalescer + payload-reshape ---

pub mod OutputAppendLine;

pub mod OutputChannelAppend;

pub mod OutputChannelCoalesce;

pub mod OutputChannelHide;

pub mod OutputChannelReplace;

pub mod OutputReplace;

// --- Progress: channel-drain coalescer + payload reshape ---

pub mod ProgressEnd;

pub mod ProgressReport;

pub mod ProgressStart;

// --- Webview ---

pub mod WebviewDispose;

pub mod WebviewPostMessage;

pub mod WebviewLifecycle;

// --- Window / Workspace ---

pub mod WindowShowMessage;

// --- Decoration batching ---

pub mod DecorationTypeLifecycle;

// --- Misc with logic ---

pub mod OpenExternal;

pub mod SecurityIncident;

// --- StatusBar ---

pub mod StatusBarLifecycle;

pub mod StatusBarMessage;

pub mod SetStatusBarText;

pub mod DisposeStatusBarItem;

// --- Debug ---

pub mod DebugLifecycle;

// --- Editor text mutations ---

pub mod ApplyTextEdits;

pub mod SetTextEditorDecorations;

// --- Language configuration ---

pub mod SetLanguageConfiguration;

// --- Command registry ---

pub mod RegisterCommand;

pub mod UnregisterCommand;

// --- Provider unregistration (multi-step logic only) ---

pub mod UnregisterSCMProvider;

// --- Terminal ---

pub mod TerminalLifecycle;

pub mod WindowCreateTerminal;

// --- SCM registration ---

pub mod RegisterSCMProvider;

pub mod RegisterSCMResourceGroup;

// --- Language-feature provider registration ---

pub mod RegisterLanguageProvider;

// --- SCM group update ---

pub mod UpdateSCMGroup;
