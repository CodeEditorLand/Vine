//! # Vine::Protocol::Decode::Descriptor: one leaf per `Parse*` helper
//!
//! ## Contract
//!
//! - Declares the descriptor decoders: `ParseEnumValue`, `ParseEnumeration`,
//!   `ParseField`, `ParseFile`, `ParseMessage`, `ParseMessageOptions`,
//!   `ParseMethod`, `ParseOneof` and `ParseService`.
//! - Declares the `Enums` category (`ParseEnumValue`, `ParseEnumeration`) and
//!   the `Messages` category (`ParseField`, `ParseFile`, `ParseMessage`,
//!   `ParseMessageOptions`, `ParseMethod`, `ParseOneof`, `ParseService`); each
//!   category router declares its children from `Descriptor/<Child>.rs`.
//! - Public re-export contract: `pub use Enums::*;`, `pub use Messages::*;`
//!   preserve every old path `Descriptor::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one decoder.

pub mod Enums;

pub mod Messages;

pub use Enums::*;

pub use Messages::*;
