//! # Vine::Protocol::Decode::Descriptor::Messages: message, field, method and service decoders
//!
//! Router for the message, field, method, oneof, service and file children;
//! each child owns one decoder.

#[path = "ParseField.rs"]
pub mod ParseField;

#[path = "ParseFile.rs"]
pub mod ParseFile;

#[path = "ParseMessage.rs"]
pub mod ParseMessage;

#[path = "ParseMessageOptions.rs"]
pub mod ParseMessageOptions;

#[path = "ParseMethod.rs"]
pub mod ParseMethod;

#[path = "ParseOneof.rs"]
pub mod ParseOneof;

#[path = "ParseService.rs"]
pub mod ParseService;
