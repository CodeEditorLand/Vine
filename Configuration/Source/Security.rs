//! # Vine::Security: session auth and transport security helpers
//!
//! ## Contract
//!
//! - `Token::SessionToken::Fn() -> &'static str`: the process-wide per-session
//!   shared secret. Read from `Env::AuthTokenEnv::Const` when present and
//!   non-empty; otherwise generated at runtime from 32 cryptographically random
//!   bytes (64 lowercase hex characters) and cached for the process lifetime.
//! - `Env::AuthTokenMetadataKey::Const`: the gRPC metadata key
//!   (`x-vine-auth-token`) that carries the token on every client request.
//! - `Token::AttachToken::Fn(<Request>)`: attaches `Token::SessionToken::Fn()`
//!   as request metadata.
//! - `Token::TokensMatch::Fn(<Provided>, <Expected>) -> bool`: constant-time
//!   comparison.
//! - `Loopback::AssertLoopback::Fn(<Address>, <ServerName>) ->
//!   Result<(), VineError>`: refuses any non-loopback bind address before a
//!   listener is created.
//! - `TLS::TLSEnabled::Fn() -> bool`: reads `Env::EnableTLSEnv::Const`
//!   (`1`/`true`/`yes`).
//! - `TLS::ServerTLSFromEnv::Fn() -> Result<Option<ServerTlsConfig>,
//!   VineError>` and `TLS::ClientTLSFromEnv::Fn() ->
//!   Result<Option<ClientTlsConfig>, VineError>`: when TLS is enabled, build
//!   the tonic server/client configuration from `Env::TLSCertEnv::Const`,
//!   `Env::TLSKeyEnv::Const` and optional `Env::TLSCaEnv::Const`.
//! - `MUST NOT` log, format or include the session token in an error message.
//!
//! ## Limits
//!
//! - The token is process-local; a child process receives it through
//!   `VINE_AUTH_TOKEN` in its environment.
//! - TLS certificate/key files are read as PEM paths; no certificate generation
//!   or rotation is performed here.
//!
//! Because: a loopback socket is reachable by every local user, so the bind
//! assertion and the per-session token are independent layers; neither alone
//! authenticates the caller.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Env;

pub mod Loopback;

pub mod TLS;

pub mod Token;

#[cfg(test)]
mod Test;
