//! # Vine::Protocol
//!
//! Views over the compiled protobuf schema. This module reads the descriptor
//! the build script emits; it never re-parses `.proto` text and never
//! maintains a second hand-written message table.
//!
//! - [`Descriptor`] - the compiled `FileDescriptorSet`, decoded into typed
//!   records for files, messages, fields, enums, services and methods.
//!
//! Schema index: `Protocol` declares its child modules.

pub mod Descriptor;
