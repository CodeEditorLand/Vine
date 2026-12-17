//! # Vine::Protocol: views over the compiled protobuf schema
//!
//! ## What this is
//!
//! Reads the descriptor the build script emits into typed records for files,
//! messages, fields, enums, services and methods (`Descriptor` child); it
//! never re-parses `.proto` text and keeps no second hand-written message
//! table.
//!
//! ## What it refuses
//!
//! - A hand-written schema copy: the descriptor is the only source of message
//!   shape.
//! Schema index: `Protocol` declares its child modules.

pub mod Descriptor;
