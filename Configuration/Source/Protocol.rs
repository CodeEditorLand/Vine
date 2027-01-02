//! # Vine::Protocol: the compiled schema, decoded
//!
//! ## Contract
//!
//! - `Query::Files::Fn() -> Vec<Protocol::Contract::File::ContractFile>`: decodes the embedded
//!   `FileDescriptorSet` that `Build.rs` emits to `OUT_DIR`.
//! - `Decode::ParseSet::Fn(<Bytes>) -> Vec<Protocol::Contract::File::ContractFile>`: walks the
//!   protobuf wire format directly, without depending on the generator that
//!   produced the file, so the inventory it reports is an independent witness.
//! - `Query::Messages::Fn(<Files>) -> Vec<Protocol::Contract::Message::ContractMessageRow>` /
//!   `Query::Methods::Fn(<Files>) -> Vec<(String, Protocol::Contract::Method::ContractMethod)>`:
//!   flatten messages (including nested and map entries) and service methods.
//! - `MUST` stop on a malformed byte sequence and return what was decoded so
//!   far: a truncated varint, a length past the buffer or an unsupported wire
//!   type ends the walk (`Option` / `break`) and never invents a field.
//! - `MUST NOT` carry a hand-written message table: every name comes from
//!   [`Artifact::Const`].
//!
//! ## Limits
//!
//! - Does not validate the descriptor against the `.proto` source; it reports
//!   only what the compiled bytes contain.
//! - Invalid UTF-8 in a descriptor string is replaced (`from_utf8_lossy`), not
//!   rejected.
//!
//! Because: field numbers, streaming directions and resolved type references
//! exist only in the compiled descriptor; a lexical scan of `.proto` text
//! cannot see them.

pub mod Artifact;

pub mod Contract;

pub mod Decode;

pub mod Query;

#[cfg(test)]
mod Test;
