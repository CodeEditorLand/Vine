//! # Vine::Test::Security: end-to-end gRPC auth (interceptor + client token)
//!
//! ## Contract
//!
//! Each test is one leaf under `Test/Security/` with `Fn` as the test function;
//! the `MountainService` stub, `Serve`/`Request_With_Peer` helpers and the
//! envelope stream type are sibling helper leaves.
//!
//! - `Interceptor_Accepts_Token_And_Rejects_Missing`: binds a real tonic
//!   `MountainService` server on loopback with
//!   `SessionInterceptor::FromSession` and calls it through
//!   `MountainServiceClient`: a request with `Security::AttachToken` succeeds,
//!   a request without metadata is rejected `Unauthenticated`, and a request
//!   with a wrong token is rejected `Unauthenticated`.
//! - `Interceptor_Rejects_NonLoopback_And_Missing_Peer` proves the interceptor
//!   refuses requests without loopback peer information before checking the
//!   token.
//! - `Interceptor_New_Uses_Explicit_Token`: proves `SessionInterceptor::New`
//!   accepts the explicit token and rejects the process session token.
//! - `Cocoon_Security_Constants_Match_Vine`: reads Cocoon's
//!   `Source/Configuration/Route/Value/TLSEnv.ts`,
//!   `Source/Protocol/Relay/Value/RelayTokenHeader.ts`,
//!   `Source/Protocol/Relay/Function/Transport/CreateRelay.ts` and
//!   `Source/Protocol/Relay/Function/Address/Connection.ts` and asserts the TS
//!   mirror uses Vine's exact env/header literals (`MOUNTAIN_ENABLE_TLS`,
//!   `x-vine-auth-token`, `VINE_AUTH_TOKEN`, `MOUNTAIN_TLS_CA`).
//! - `Consumers_Use_Vine_Security_Helpers`: reads Mountain's
//!   `Vine/Server/Initialize.rs` and Air's `Binary/Support/Daemon/RunDaemon.rs`
//!   and asserts both servers use
//!   `Server::Security::SessionInterceptor::SecuritySessionInterceptor::FromPolicy`,
//!   `Security::TLS::ServerTLSFromEnv` and a Vine interceptor wrapper
//!   (`InterceptedService::new` or tonic `with_interceptor`), and neither
//!   hand-rolls the `x-vine-auth-token` header.
//!
//! ## Limits
//!
//! - Uses a stub `MountainService` implementation returning empty responses; it
//!   proves the transport authentication path, not service behaviour.
//! - TLS is covered by the `Security` unit tests (`ServerTLSFromEnv` /
//!   `ClientTLSFromEnv`); this file runs plaintext loopback.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Security/Cocoon_Security_Constants_Match_Vine.rs"]
mod Cocoon_Security_Constants_Match_Vine;
#[path = "Security/Consumers_Use_Vine_Security_Helpers.rs"]
mod Consumers_Use_Vine_Security_Helpers;
#[path = "Security/EnvelopeStream.rs"]
mod EnvelopeStream;
#[path = "Security/Interceptor_Accepts_Token_And_Rejects_Missing.rs"]
mod Interceptor_Accepts_Token_And_Rejects_Missing;
#[path = "Security/Interceptor_New_Uses_Explicit_Token.rs"]
mod Interceptor_New_Uses_Explicit_Token;
#[path = "Security/Interceptor_Policy_Parity.rs"]
mod Interceptor_Policy_Parity;
#[path = "Security/Interceptor_Rejects_NonLoopback_And_Missing_Peer.rs"]
mod Interceptor_Rejects_NonLoopback_And_Missing_Peer;
#[path = "Security/Request_With_Peer.rs"]
mod Request_With_Peer;
#[path = "Security/Serve.rs"]
mod Serve;
#[path = "Security/Stub.rs"]
mod Stub;
