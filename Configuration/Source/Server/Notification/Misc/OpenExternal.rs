//! # Vine::Server::Notification::Misc::OpenExternal: `openExternal`
//!
//! ## Contract
//!
//! - `Policy::Fn(<URI>) -> Result<(), String>`: accepts only a non-empty URI of
//!   at most `MaxURIBytes::Const` bytes with a non-empty scheme and body, a
//!   scheme admitted by the one shared
//!   `Common::URI::Scheme::Capability::OpenExternal` policy, and - for
//!   `http`/`https` - a parseable `http::Uri` with an authority.
//! - `Fn(<Host>, <Parameter>)`: reads `uri`, validates it with `Policy::Fn`,
//!   asks the embedder through `VineHost::AuthorizeExternalURI`, evaluates the
//!   answer through `Hosted::Authorization` (`Requirement::UserConsent`), and
//!   only then hands the URI to `open::that` on a blocking task.
//! - Refuses an empty URI, a URI without a scheme or body, an over-long URI, a
//!   scheme refused by `Common::URI::Scheme::Capability::OpenExternal`, an
//!   `http`/`https` URI without authority (`Policy::Fn`, `Result`) and a URI
//!   the embedder does not authorize (`if`).
//!
//! ## Limits
//!
//! - Does not inspect the path or host, and does not guarantee the OS launch
//!   succeeded: the `open::that` outcome is logged, not returned.
//!
//! Because: the shared external-open policy makes the accepted schemes one
//! declaration and the host hook gives the embedder a consent point; before it,
//! any non-empty string was handed to the opener.

#[path = "OpenExternal/MaxURIBytes.rs"]
pub mod MaxURIBytes;

#[path = "OpenExternal/Policy.rs"]
pub mod Policy;

/// Handles `openExternal`: validate, authorize, then launch off the runtime.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let URI = V!(Parameter |> Key("uri") |> Texted |> Or(""));

	match Policy::Fn(URI) {
		Err(Reason) => {
			dev_log!(
				"grpc",

				"warn: [OpenExternal] refused uri={} reason={}",

				URI,

				Reason
			);

			return;
		},

		Ok(_) => {},
	}

	// User consent is decided by the single authorization evaluator: the
	// embedder hook maps to a consent state, and a refusal records the audit
	// diagnostic before the same log line is emitted.
	let Consent = if Host.AuthorizeExternalURI(URI) {
		Hosted::Authorization::UserConsent::Granted
	} else {
		Hosted::Authorization::UserConsent::Denied
	};

	let Policy = Hosted::Authorization::Policy {
		UserConsent:Consent,

		..Default::default()
	};

	let Outcome = Hosted::Authorization::Evaluate(
		&[Hosted::Authorization::Requirement::UserConsent],

		&Policy,
	);

	if !Outcome.Decision.Is_Allowed() {
		let _ = Outcome.Audit.Record();

		dev_log!(
			"grpc",

			"warn: [OpenExternal] refused uri={} reason=host did not \
			 authorize it",
			URI
		);

		return;
	}

	let Owned = URI.to_string();

	let Task = Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,

		move || open::that(&Owned),
	)
	.await;

	match Task.await {
		Ok(Ok(())) => dev_log!("grpc", "[OpenExternal] uri={} ok", URI),

		Ok(Err(Error)) => {
			dev_log!("grpc", "[OpenExternal] uri={} err={}", URI, Error)
		},

		Err(JoinError) => {
			dev_log!(
				"grpc",

				"[OpenExternal] uri={} join err={}",

				URI,

				JoinError
			)
		},
	}
}

#[cfg(test)]
mod Tests {
	#[test]
	fn SharedOpenExternalPolicyPasses() {
		for URI in [
			"https://example.test/a",

			"http://example.test",

			"mailto:someone@example.test",

			"vscode:extension/foo.bar",

			"ftp://example.test/file",

			"ssh://host/path",

			"git:revision",

			"fcd://localhost/a",

			"my-extension:value",
		] {
			assert!(Policy(URI).is_ok(), "{}", URI);
		}
	}

	#[test]
	fn AnEmptyURIIsRefused() {
		assert!(Policy("").is_err());
	}

	#[test]
	fn AUrilessSchemeIsRefused() {
		assert!(Policy("example.test").is_err());
	}

	#[test]
	fn InternalAndFileSchemesAreRefused() {
		assert!(Policy("file:///etc/passwd").is_err());

		assert!(Policy("untitled:Untitled-1").is_err());

		assert!(Policy("vscode-userdata:/tmp/a").is_err());

		assert!(Policy("tauri://localhost").is_err());

		assert!(Policy("sky://event/x").is_err());
	}

	#[test]
	fn AnOversizeURIIsRefused() {
		assert!(
			Policy(&format!(
				"https://example.test/{}",

				"a".repeat(MaxURIBytes)
			))
			.is_err()
		);
	}

	use super::{MaxURIBytes::Const as MaxURIBytes, Policy::Fn as Policy, *};
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
