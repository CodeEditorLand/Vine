//! # Vine::Protocol::Query: flatten the decoded schema
//!
//! ## Contract
//!
//! - Declares `Files`, `Messages` and `Methods`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one query.

pub mod Files;

pub mod Messages;

pub mod Methods;
