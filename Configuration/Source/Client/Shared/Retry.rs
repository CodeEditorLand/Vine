//! # Shared::Retry: the connection retry budget
//!
//! ## What this is
//!
//! The delay between attempts and the ceiling the doubling series is clamped
//! to.
//!
//! ## What it refuses
//!
//! - An unbounded wait: the ceiling keeps a dead sidecar from holding boot.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Ceiling;

pub mod Delay;
