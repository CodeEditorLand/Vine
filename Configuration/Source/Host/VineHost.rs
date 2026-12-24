//! # Vine::Host::VineHost: the embedder-facing seam trait
//!
//! ## Contract
//!
//! - `Trait`: the embedder-facing seam between Vine and its host runtime.
//!   Implementations belong in the embedder crate (Mountain, Air, ...), not in
//!   Vine.
//!
//! ## Limits
//!
//! - Every method is infallible; embedders own what their state exposes and
//!   what a renderer emit does.

use std::sync::Arc;

use serde_json::Value;

use super::ApplicationStateAccess;

use super::IPCProvider;

use super::RendererEmitter;

/// The embedder-facing seam between Vine and its host runtime.
///
/// Implementations belong in the embedder crate (Mountain, Air, ...), not in
/// Vine.
pub trait Trait: Send + Sync {
	/// Returns the embedder's application state for handler use.
	fn ApplicationState(&self) -> &dyn ApplicationStateAccess::Trait;

	/// Emits a JSON event on the named renderer channel. No-op for embedders
	/// that have no renderer (e.g. Air).
	fn EmitToRenderer(&self, Channel:&str, Payload:Value);

	/// Returns a cheap-to-clone renderer event sink. Used by handlers
	/// with long-lived flushers that need to emit from a background
	/// task without borrowing the full host.
	fn RendererEmitter(&self) -> Arc<dyn RendererEmitter::Trait>;

	/// Returns the cross-channel IPC provider. Used by handlers that need to
	/// re-enter the IPC bus (e.g. tree-view registration that needs to call
	/// `sky:replay-events`).
	fn IPCProvider(&self) -> Arc<dyn IPCProvider::Trait>;

	/// Unregisters a provider by handle. Embedders that maintain a provider
	/// registry route this to their `ProviderRegistration` table; embedders
	/// without a registry silently discard.
	fn UnregisterProvider(&self, Handle:u32);

	/// Inserts a proxied command into the embedder's command dispatch registry.
	/// `SideCarIdentifier` is the gRPC sidecar to proxy to (e.g.
	/// `"cocoon-main"`). No-op for embedders without a command registry.
	fn RegisterCommandInRegistry(&self, CommandID:&str, SideCarIdentifier:&str);

	/// Decides whether an external URI may be handed to the operating system.
	///
	/// The default returns `true` so existing embedders keep compiling; the
	/// scheme allowlist in `OpenExternal` still applies before this is called.
	/// An embedder with a consent UI or a URI policy should override this and
	/// return `false` for anything it has not authorized.
	fn AuthorizeExternalURI(&self, _Uri:&str) -> bool { true }

	/// Removes a command from the embedder's dispatch registry.
	/// No-op for embedders without a command registry.
	fn UnregisterCommandInRegistry(&self, CommandID:&str);

	// --- Terminal operations ---

	/// Spawns a background task that sends `Text` to the PTY identified by
	/// `TerminalID`. No-op for embedders without terminal support.
	fn SpawnSendTextToTerminal(&self, TerminalID:u64, Text:String);

	/// Spawns a background task that disposes the PTY identified by
	/// `TerminalID`. No-op for embedders without terminal support.
	fn SpawnDisposeTerminal(&self, TerminalID:u64);

	/// Creates a new PTY terminal with the given options JSON and returns
	/// `Some({ "id": u64, "pid": u64, "name": string })` on success, `None`
	/// on failure or for embedders without terminal support.
	fn CreateTerminal<'a>(
		&'a self,

		Options:&'a Value,
	) -> futures::future::BoxFuture<'a, Option<Value>>;

	// --- SCM operations ---

	/// Registers an SCM provider in the embedder's `ProviderRegistration`
	/// table. Called once per `vscode.scm.createSourceControl(...)`
	/// invocation.
	fn RegisterSCMInRegistry(
		&self,

		Handle:u32,

		SCMID:&str,

		Label:&str,

		ExtID:&str,
	);

	/// Forwards a `CreateSourceControl` call to the embedder's
	/// `SourceControlManagementProvider`. Errors are logged internally.
	fn CreateSourceControl<'a>(
		&'a self,

		Payload:Value,
	) -> futures::future::BoxFuture<'a, ()>;

	/// Forwards an `UpdateSourceControlGroup` call to the embedder's
	/// `SourceControlManagementProvider`. Errors are logged internally.
	fn UpdateSourceControlGroup<'a>(
		&'a self,

		SCMHandle:u32,

		Payload:Value,
	) -> futures::future::BoxFuture<'a, ()>;

	// --- Language-feature provider registration ---

	/// Registers a language-feature provider by normalised type name.
	/// `TypeName` is the wire method stripped of `register_` prefix and
	/// optional `_provider` suffix (e.g. `"hover"`, `"completion_item"`).
	/// Returns `true` if the type was recognised and the registration was
	/// inserted; `false` for unknown type names (no-op embedders always return
	/// `false`).
	fn RegisterLanguageProvider(
		&self,

		Handle:u32,

		TypeName:&str,

		Payload:&Value,
	) -> bool;

	/// Persists a resource-state snapshot for an SCM group in the embedder's
	/// SCM marker registry. `SCMHandle` is the provider handle,
	/// `GroupID` identifies the group within that provider, and
	/// `ResourceStates` is the raw JSON array of resource state objects.
	/// No-op for embedders without SCM marker support.
	fn UpdateSCMGroupMarkers(
		&self,

		SCMHandle:u32,

		GroupID:&str,

		ResourceStates:&Value,
	);
}
