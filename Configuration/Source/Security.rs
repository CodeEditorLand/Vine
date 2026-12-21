//! # Vine::Security: session auth and transport security helpers
//!
//! ## Contract
//!
//! - `SessionToken() -> &'static str`: the process-wide per-session shared
//!   secret. Read from `VINE_AUTH_TOKEN` when present and non-empty; otherwise
//!   generated at runtime from 32 cryptographically random bytes (64 lowercase
//!   hex characters) and cached for the process lifetime.
//! - `AuthTokenMetadataKey`: the gRPC metadata key (`x-vine-auth-token`) that
//!   carries the token on every client request.
//! - `AttachToken(<Request>)`: attaches `SessionToken()` as request metadata.
//! - `TokensMatch(<Provided>, <Expected>) -> bool`: constant-time comparison.
//! - `AssertLoopback(<Address>, <ServerName>) -> Result<(), VineError>`:
//!   refuses any non-loopback bind address before a listener is created.
//! - `TLSEnabled() -> bool`: reads `MOUNTAIN_ENABLE_TLS` (`1`/`true`/`yes`).
//! - `ServerTLSFromEnv() -> Result<Option<ServerTlsConfig>, VineError>` and
//!   `ClientTLSFromEnv() -> Result<Option<ClientTlsConfig>, VineError>`: when
//!   TLS is enabled, build the tonic server/client configuration from
//!   `MOUNTAIN_TLS_CERT`, `MOUNTAIN_TLS_KEY` and optional `MOUNTAIN_TLS_CA`.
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

use std::{net::SocketAddr, sync::OnceLock};

use ring::rand::SecureRandom;

use crate::Error::VineError;

/// Environment variable carrying the per-session shared secret.
pub const AuthTokenEnv:&str = "VINE_AUTH_TOKEN";

/// gRPC metadata key carrying the per-session shared secret.
pub const AuthTokenMetadataKey:&str = "x-vine-auth-token";

/// Environment variable enabling TLS on Vine servers and clients.
pub const EnableTLSEnv:&str = "MOUNTAIN_ENABLE_TLS";

/// Environment variable naming the PEM server certificate path.
pub const TLSCertEnv:&str = "MOUNTAIN_TLS_CERT";

/// Environment variable naming the PEM server private key path.
pub const TLSKeyEnv:&str = "MOUNTAIN_TLS_KEY";

/// Environment variable naming the optional PEM CA certificate path used by
/// clients to verify the server certificate.
pub const TLSCaEnv:&str = "MOUNTAIN_TLS_CA";

/// Number of random bytes in a generated session token.
pub const TokenBytes:usize = 32;

static SESSION_TOKEN:OnceLock<String> = OnceLock::new();

/// Generate a fresh session token from 32 random bytes, hex-encoded.
pub fn GenerateToken() -> String {
	let Random = ring::rand::SystemRandom::new();

	let mut Bytes = [0u8; TokenBytes];

	Random.fill(&mut Bytes).expect("system random source is available");

	Hosted::Hex::Fn(&Bytes)
}

/// The process-wide per-session shared secret.
///
/// Reads `VINE_AUTH_TOKEN` when it is set and non-empty; otherwise generates
/// and caches a token. The value is never logged.
pub fn SessionToken() -> &'static str {
	SESSION_TOKEN.get_or_init(|| {
		match std::env::var(AuthTokenEnv) {
			Ok(Value) if !Value.trim().is_empty() => Value.trim().to_string(),

			_ => GenerateToken(),
		}
	})
}

/// Constant-time comparison of a provided token and the expected token.
pub fn TokensMatch(Provided:&str, Expected:&str) -> bool {
	if Provided.is_empty() || Expected.is_empty() {
		return false;
	}

	ring::constant_time::verify_slices_are_equal(
		Provided.as_bytes(),
		Expected.as_bytes(),
	)
	.is_ok()
}

/// Attach the session token to an outbound gRPC request.
pub fn AttachToken<T>(Request:&mut tonic::Request<T>) -> Result<(), VineError> {
	let Value = tonic::metadata::MetadataValue::try_from(SessionToken())
		.map_err(|_| {
			VineError::RPCError(
				"failed to encode the Vine session token metadata".to_string(),
			)
		})?;

	Request.metadata_mut().insert(AuthTokenMetadataKey, Value);

	Ok(())
}

/// Refuse a bind address that is not loopback.
pub fn AssertLoopback(
	Address:SocketAddr,

	ServerName:&str,
) -> Result<(), VineError> {
	if !Address.ip().is_loopback() {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} may only bind a loopback address, got {}",
			ServerName, Address
		)));
	}

	Ok(())
}

/// Whether optional TLS is enabled through `MOUNTAIN_ENABLE_TLS`.
pub fn TLSEnabled() -> bool {
	match std::env::var(EnableTLSEnv) {
		Ok(Value) => {
			matches!(
				Value.trim().to_ascii_lowercase().as_str(),
				"1" | "true" | "yes" | "on"
			)
		},

		Err(_) => false,
	}
}

/// Build the tonic server TLS configuration from the environment.
///
/// Returns `Ok(None)` when TLS is disabled. When enabled, both
/// `MOUNTAIN_TLS_CERT` and `MOUNTAIN_TLS_KEY` must name readable PEM files.
pub fn ServerTLSFromEnv()
-> Result<Option<tonic::transport::ServerTlsConfig>, VineError> {
	if !TLSEnabled() {
		return Ok(None);
	}

	let CertPath = std::env::var(TLSCertEnv).map_err(|_| {
		VineError::RPCError(format!(
			"{} is enabled but {} is not set",
			EnableTLSEnv, TLSCertEnv
		))
	})?;

	let KeyPath = std::env::var(TLSKeyEnv).map_err(|_| {
		VineError::RPCError(format!(
			"{} is enabled but {} is not set",
			EnableTLSEnv, TLSKeyEnv
		))
	})?;

	let Cert = std::fs::read(&CertPath).map_err(|Error| {
		VineError::RPCError(format!(
			"failed to read TLS certificate {}: {}",
			CertPath, Error
		))
	})?;

	let Key = std::fs::read(&KeyPath).map_err(|Error| {
		VineError::RPCError(format!(
			"failed to read TLS private key {}: {}",
			KeyPath, Error
		))
	})?;

	Ok(Some(
		tonic::transport::ServerTlsConfig::new()
			.identity(tonic::transport::Identity::from_pem(Cert, Key)),
	))
}

/// Build the tonic client TLS configuration from the environment.
///
/// Returns `Ok(None)` when TLS is disabled. When enabled, uses the PEM CA at
/// `MOUNTAIN_TLS_CA` when set; otherwise relies on native trust roots.
pub fn ClientTLSFromEnv()
-> Result<Option<tonic::transport::ClientTlsConfig>, VineError> {
	if !TLSEnabled() {
		return Ok(None);
	}

	let mut Config = tonic::transport::ClientTlsConfig::new();

	if let Ok(CaPath) = std::env::var(TLSCaEnv) {
		if !CaPath.trim().is_empty() {
			let Ca = std::fs::read(CaPath.trim()).map_err(|Error| {
				VineError::RPCError(format!(
					"failed to read TLS CA certificate {}: {}",
					CaPath, Error
				))
			})?;

			Config = Config
				.ca_certificate(tonic::transport::Certificate::from_pem(Ca));
		} else {
			Config = Config.with_native_roots();
		}
	} else {
		Config = Config.with_native_roots();
	}

	Ok(Some(Config))
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// A generated token is 64 lowercase hex characters and never empty.
	#[test]
	fn GeneratedTokensAreWellFormed() {
		let Token = GenerateToken();

		assert_eq!(Token.len(), TokenBytes * 2);

		assert!(
			Token
				.chars()
				.all(|C| C.is_ascii_hexdigit() && !C.is_ascii_uppercase())
		);

		assert!(!Token.is_empty());
	}

	/// Two generated tokens differ (32 random bytes).
	#[test]
	fn GeneratedTokensAreUnique() {
		assert_ne!(GenerateToken(), GenerateToken());
	}

	/// Token comparison accepts the exact token and rejects empty or changed
	/// values.
	#[test]
	fn TokenComparisonRejectsMismatches() {
		let Token = GenerateToken();

		assert!(TokensMatch(&Token, &Token));

		assert!(!TokensMatch("", &Token));

		assert!(!TokensMatch(&Token, ""));

		let mut Wrong = Token.clone();

		Wrong.pop();

		Wrong.push(if Token.ends_with('0') { '1' } else { '0' });

		assert!(!TokensMatch(&Wrong, &Token));

		assert!(!TokensMatch("short", &Token));
	}

	/// Token comparison requires exact bytes: padding, case change, longer
	/// value and non-ASCII input are all rejected.
	#[test]
	fn TokenComparisonRequiresExactBytes() {
		let Token = GenerateToken();

		assert!(TokensMatch(&Token, &Token));

		assert!(!TokensMatch(&format!(" {Token}"), &Token));

		assert!(!TokensMatch(&format!("{Token} "), &Token));

		assert!(!TokensMatch(&Token.to_uppercase(), &Token));

		assert!(!TokensMatch(&format!("{Token}0"), &Token));

		assert!(!TokensMatch(&format!("0{Token}"), &Token));

		assert!(!TokensMatch("tökén", &Token));
	}

	/// Loopback addresses (IPv4 and IPv6) pass the bind assertion; wildcard
	/// and LAN addresses are refused.
	#[test]
	fn LoopbackAssertionRefusesNonLoopback() {
		assert!(
			AssertLoopback("127.0.0.1:50051".parse().unwrap(), "Test").is_ok()
		);

		assert!(AssertLoopback("[::1]:50051".parse().unwrap(), "Test").is_ok());

		assert!(
			AssertLoopback("0.0.0.0:50051".parse().unwrap(), "Test").is_err()
		);

		assert!(AssertLoopback("[::]:50051".parse().unwrap(), "Test").is_err());

		assert!(
			AssertLoopback("192.168.1.10:50051".parse().unwrap(), "Test")
				.is_err()
		);
	}

	/// The metadata key is a valid lowercase gRPC header name.
	#[test]
	fn TokenMetadataKeyIsValid() {
		let Key =
			tonic::metadata::MetadataKey::<tonic::metadata::Ascii>::from_static(
				AuthTokenMetadataKey,
			);

		assert_eq!(Key.as_str(), "x-vine-auth-token");
	}

	/// Attaching the token inserts the expected metadata value.
	#[test]
	fn AttachTokenInsertsMetadata() {
		let mut Request = tonic::Request::new(());

		AttachToken(&mut Request).expect("token attaches");

		let Value = Request
			.metadata()
			.get(AuthTokenMetadataKey)
			.expect("metadata present")
			.to_str()
			.expect("ascii value");

		assert!(TokensMatch(Value, SessionToken()));
	}

	/// Serializes the TLS environment tests: the variables are process-wide.
	static TLS_ENV_LOCK:std::sync::Mutex<()> = std::sync::Mutex::new(());

	/// TLS is off by default and both config builders return `Ok(None)`.
	#[test]
	fn TLSDisabledByDefault() {
		let _Guard =
			TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

		// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
		unsafe {
			std::env::remove_var(EnableTLSEnv);

			std::env::remove_var(TLSCertEnv);

			std::env::remove_var(TLSKeyEnv);

			std::env::remove_var(TLSCaEnv);
		}

		assert!(!TLSEnabled());

		assert!(ServerTLSFromEnv().expect("server tls disabled").is_none());

		assert!(ClientTLSFromEnv().expect("client tls disabled").is_none());
	}

	/// Enabling TLS without `MOUNTAIN_TLS_CERT` / `MOUNTAIN_TLS_KEY` refuses
	/// the server config; the client config is built (native roots or CA).
	#[test]
	fn TLSEnabledRequiresCertAndKey() {
		let _Guard =
			TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

		// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
		unsafe {
			std::env::set_var(EnableTLSEnv, "true");

			std::env::remove_var(TLSCertEnv);

			std::env::remove_var(TLSKeyEnv);

			std::env::remove_var(TLSCaEnv);
		}

		assert!(TLSEnabled());

		let Error = ServerTLSFromEnv().expect_err("missing cert/key refused");

		assert!(
			matches!(Error, VineError::RPCError(_)),
			"unexpected error: {Error}"
		);

		assert!(
			!format!("{Error}").contains(SessionToken()),
			"error must not leak the session token"
		);

		assert!(ClientTLSFromEnv().expect("client tls").is_some());

		// SAFETY: serialized by TLS_ENV_LOCK.
		unsafe {
			std::env::remove_var(EnableTLSEnv);
		}
	}

	/// Enabling TLS with unreadable PEM paths refuses the server config with a
	/// path-naming error.
	#[test]
	fn TLSEnabledRefusesUnreadablePEM() {
		let _Guard =
			TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

		// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
		unsafe {
			std::env::set_var(EnableTLSEnv, "1");

			std::env::set_var(TLSCertEnv, "/nonexistent/vine-cert.pem");

			std::env::set_var(TLSKeyEnv, "/nonexistent/vine-key.pem");

			std::env::remove_var(TLSCaEnv);
		}

		let Error = ServerTLSFromEnv().expect_err("unreadable cert refused");

		assert!(
			matches!(Error, VineError::RPCError(_)),
			"unexpected error: {Error}"
		);

		assert!(
			format!("{Error}").contains("/nonexistent/vine-cert.pem"),
			"{Error}"
		);

		// SAFETY: serialized by TLS_ENV_LOCK.
		unsafe {
			std::env::remove_var(EnableTLSEnv);

			std::env::remove_var(TLSCertEnv);

			std::env::remove_var(TLSKeyEnv);
		}
	}

	/// Enabling TLS with an unreadable `MOUNTAIN_TLS_CA` refuses the client
	/// config with a path-naming error.
	#[test]
	fn ClientTLSRefusesUnreadableCA() {
		let _Guard =
			TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

		// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
		unsafe {
			std::env::set_var(EnableTLSEnv, "1");

			std::env::set_var(TLSCaEnv, "/nonexistent/vine-ca.pem");
		}

		let Error = ClientTLSFromEnv().expect_err("unreadable CA refused");

		assert!(
			matches!(Error, VineError::RPCError(_)),
			"unexpected error: {Error}"
		);

		assert!(
			format!("{Error}").contains("/nonexistent/vine-ca.pem"),
			"{Error}"
		);

		assert!(
			!format!("{Error}").contains(SessionToken()),
			"error must not leak the session token"
		);

		// SAFETY: serialized by TLS_ENV_LOCK.
		unsafe {
			std::env::remove_var(EnableTLSEnv);

			std::env::remove_var(TLSCaEnv);
		}
	}
}
