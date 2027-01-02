//! # Vine::Protocol::Decode: walk the descriptor wire format
//!
//! ## Contract
//!
//! - `ParseSet::Fn(<Bytes>) -> Vec<Protocol::Contract::File::FileRow>`: decodes a
//!   `FileDescriptorSet`; a malformed byte sequence stops the walk at the last
//!   complete field.
//! - `Descriptor`: one leaf per `Parse*` helper.
//! - `Text`: string decoding and name joining helpers.
//! - `Reader`: cursor over a protobuf wire buffer; every read returns `None`
//!   past the end or on an unsupported wire type instead of panicking.
//!
//! ## Limits
//!
//! - Does not validate the descriptor against the `.proto` source.

pub mod Descriptor;

pub mod ParseSet;

pub mod Reader;

pub mod Text;
