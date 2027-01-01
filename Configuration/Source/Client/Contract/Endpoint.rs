//! # Client::Contract::Endpoint: one typed endpoint, parsed once
//!
//! ## Contract
//!
//! - `Endpoint::EndpointEndpoint::Parse(<Text>) -> Result<Endpoint::EndpointEndpoint, VineError>`:
//!   accepts `host:port`, `http://host:port` and `https://host:port`; a bare
//!   authority defaults to `Scheme::EndpointSchemeEnum::HTTP`.
//! - `Endpoint::EndpointEndpoint::URL() -> String`: renders
//!   `scheme://authority`.
//! - Refuses an empty string, a string longer than 256 bytes, whitespace, a
//!   scheme other than `http`/`https`, an empty authority, and an authority
//!   carrying a path (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not resolve or validate the host or port; any non-empty authority
//!   without `/` is accepted.

pub mod Endpoint;

pub mod Scheme;
