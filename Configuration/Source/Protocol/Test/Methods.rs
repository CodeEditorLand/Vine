//! # Vine::Protocol::Test::Methods: descriptor service and method tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `EveryMethodTypeResolvesToADeclaredMessage`,
//!   `RendererServiceReusesTheGenericMessages`,
//!   `StreamingMethodsAreDeclaredWithExpectedDirection`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod EveryMethodTypeResolvesToADeclaredMessage;

mod RendererServiceReusesTheGenericMessages;

mod StreamingMethodsAreDeclaredWithExpectedDirection;
