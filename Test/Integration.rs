//! # Vine::Test::Integration: end-to-end gRPC over Mountain/Cocoon/Vine client
//!
//! ## Contract
//!
//! Each test is one leaf under `Test/Integration/` with `Fn` as the test
//! function; the service stubs, `Serve`/`With_Token` helpers and the env mutex
//! are sibling helper leaves.
//!
//! - `Mountain_And_Cocoon_Services_Share_One_Authenticated_Server`: hosts
//!   `MountainService` and `CocoonService` on one loopback tonic router behind
//!   one `SessionInterceptor`, then calls both with `MountainServiceClient` and
//!   `CocoonServiceClient`: token-attached unary calls succeed and echo the
//!   request id/bytes, the bidi `OpenChannelFromMountain` stream opens, and
//!   missing/wrong tokens are rejected `Unauthenticated`.
//! - `Vine_Client_Pool_Roundtrips_With_Token`: drives Vine's own client pool
//!   (`ConnectToSideCar` -> `SendRequest` -> `SendNotification` ->
//!   `DisconnectFromSideCar`) against that server, proving the client path
//!   attaches the session token (`x-vine-auth-token`) that the interceptor
//!   accepts and parses the echoed JSON result.
//! - `SpawnBindTask_Serves_Through_ConnectionLimit_And_Preserves_Peer_Info`:
//!   serves `MountainService` through `Server::SpawnBindTaskWithShutdown` (the
//!   `ConnectionLimit`-wrapped listener) and proves a token-authenticated call
//!   still sees the loopback peer address through the wrapper and a missing
//!   token is rejected `Unauthenticated`.
//! - `TLS_Roundtrip_With_Generated_Cert_And_Token`: generates a self-signed
//!   certificate for `localhost`/`127.0.0.1` with `rcgen`, configures the
//!   server/client through `ServerTLSFromEnv`/`ClientTLSFromEnv` with the
//!   `MOUNTAIN_ENABLE_TLS`/`MOUNTAIN_TLS_*` env vars, and proves a real TLS
//!   round trip accepts the session token while missing/wrong tokens are
//!   rejected `Unauthenticated`.
//!
//! - `Loopback_Policy_Interceptor_Accepts_Loopback_Peer`: serves with
//!   `SessionInterceptor::FromPolicy(&Loopback_Policy())`: a loopback peer with
//!   the session token is accepted, missing and wrong tokens are rejected
//!   `Unauthenticated`.
//! - `Vine_Client_Pool_Refuses_Oversized_Payload`: a parameter JSON larger than
//!   `Client::State::Shared::Limits::Message::Const` is refused client-side
//!   with `VineError::ErrorVineError::MessageTooLarge` for both `SendRequest`
//!   and `SendNotification` before any wire call.
//! - `Vine_Client_Pool_Roundtrips_Over_TLS`: serves with
//!   `SessionInterceptor::FromPolicy(&Remote_Policy())` plus
//!   `ServerTLSFromEnv`, then drives `ConnectToSideCar` /
//!   `SendRequest` / `DisconnectFromSideCar` over `https://` so the client
//!   pool's `TLSEnabled` + `ClientTLSFromEnv` path is exercised end to end.
//! - `Renderer_Service_Surface_And_Streams_With_Token`: hosts the generic
//!   `RendererService` behind the same `SessionInterceptor`, then drives
//!   `RendererServiceClient`: token-attached `Call`/`Notify`/`Cancel` succeed,
//!   `OpenStream` carries a `Request` envelope and answers with a `Response`
//!   envelope on the same `ChannelID`, `Watch` answers with a `Notification`
//!   envelope, and a missing token is rejected `Unauthenticated`.
//!
//! ## Limits
//!
//! - Requires the default features (`client`, `server`); not built with
//!   `--no-default-features`.
//! - The service stubs echo request bytes; this proves transport, TLS, token
//!   and pool wiring, not Mountain/Cocoon business behaviour.
//! - TLS material is generated per run into a temporary directory and removed
//!   after the test; the TLS env tests serialize on a module mutex.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Integration/CocoonStub.rs"]
mod CocoonStub;
#[path = "Integration/EnvelopeStream.rs"]
mod EnvelopeStream;
#[path = "Integration/EnvLock.rs"]
mod EnvLock;
#[path = "Integration/Loopback_Policy_Interceptor_Accepts_Loopback_Peer.rs"]
mod Loopback_Policy_Interceptor_Accepts_Loopback_Peer;
#[path = "Integration/Mountain_And_Cocoon_Services_Share_One_Authenticated_Server.rs"]
mod Mountain_And_Cocoon_Services_Share_One_Authenticated_Server;
#[path = "Integration/MountainStub.rs"]
mod MountainStub;
#[path = "Integration/RendererStub.rs"]
mod RendererStub;
#[path = "Integration/Renderer_Service_Surface_And_Streams_With_Token.rs"]
mod Renderer_Service_Surface_And_Streams_With_Token;
#[path = "Integration/Serve.rs"]
mod Serve;
#[path = "Integration/Served.rs"]
mod Served;
#[path = "Integration/SpawnBindTask_Serves_Through_ConnectionLimit_And_Preserves_Peer_Info.rs"]
mod SpawnBindTask_Serves_Through_ConnectionLimit_And_Preserves_Peer_Info;
#[path = "Integration/TLS_Roundtrip_With_Generated_Cert_And_Token.rs"]
mod TLS_Roundtrip_With_Generated_Cert_And_Token;
#[path = "Integration/Vine_Client_Pool_Refuses_Oversized_Payload.rs"]
mod Vine_Client_Pool_Refuses_Oversized_Payload;
#[path = "Integration/Vine_Client_Pool_Roundtrips_Over_TLS.rs"]
mod Vine_Client_Pool_Roundtrips_Over_TLS;
#[path = "Integration/Vine_Client_Pool_Roundtrips_With_Token.rs"]
mod Vine_Client_Pool_Roundtrips_With_Token;
#[path = "Integration/With_Token.rs"]
mod With_Token;
