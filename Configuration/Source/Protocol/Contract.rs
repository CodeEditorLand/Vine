//! # Vine::Protocol::Contract: decoded descriptor value types
//!
//! ## Contract
//!
//! - Declares the decoded descriptor types: `Enumeration`, `Field`, `File`,
//!   `Message`, `Method` and `Service`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one type.

pub mod Enumeration;

pub mod Field;

pub mod File;

pub mod Message;

pub mod Method;

pub mod Service;
