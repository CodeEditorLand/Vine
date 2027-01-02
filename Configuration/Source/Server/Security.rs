//! # Vine::Server::Security: request authentication interceptor
//!
//! ## Contract
//!
//! - `SessionInterceptor::SecuritySessionInterceptor`: a tonic `Interceptor`
//!   that rejects every request whose peer address is missing
//!   (`PermissionDenied`) or is not admitted by the route policy
//!   (`PermissionDenied`) and every request whose `x-vine-auth-token` metadata
//!   is missing or does not match the session token (`Unauthenticated`).
//! - `SessionInterceptor::SecuritySessionInterceptor::FromSession()`: builds
//!   the interceptor from `Security::Token::SessionToken::Fn()` with the
//!   loopback-only policy; `New(<Token>)` accepts an explicit token;
//!   `FromPolicy(<Policy>)` uses the session token and decides peer admission
//!   through `Route::Security::Guard::Allows_Peer::Fn` (non-loopback peers only for a
//!   `Remote` policy with `TLS=Required` and `!LoopbackOnly`).
//! - `MUST NOT` log or echo the token in a status message.
//!
//! ## Limits
//!
//! - Does not authorize per-method capabilities; every authenticated caller may
//!   call every service on the server.
//! - Relies on tonic populating `TcpConnectInfo` (or
//!   `TLSConnectInfo<TcpConnectInfo>`); a transport without peer address
//!   information is rejected fail-closed.
//! - TLS is configured by the caller (`Security::TLS::ServerTLSFromEnv::Fn`),
//!   not here; a `Remote` policy's TLS requirement is checked by
//!   `Route::Security::Guard::Assert_Bind::Fn`.

pub mod SessionInterceptor;
