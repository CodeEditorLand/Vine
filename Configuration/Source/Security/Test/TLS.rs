//! # Vine::Security::Test::TLS: the TLS environment configuration tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `ClientTLSRefusesUnreadableCA`,
//!   `TLSDisabledByDefault`, `TLSEnabledRefusesUnreadablePEM`,
//!   `TLSEnabledRequiresCertAndKey`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod ClientTLSRefusesUnreadableCA;

mod TLSDisabledByDefault;

mod TLSEnabledRefusesUnreadablePEM;

mod TLSEnabledRequiresCertAndKey;
