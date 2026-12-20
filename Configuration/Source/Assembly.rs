//! # Vine::Assembly: the Vine Element's Composite assembly
//!
//! ## Contract
//!
//! - `Element_Assembly!` declares four materials (`Protocol`, `Client`,
//!   `Server`, `Policy`), requires the `socket` key and provides `protocol`,
//!   expanding `Materials`, `Addresses`, `Providers`, `Declaration` and
//!   `Graph`.
//! - `MUST` keep every material's Operation inside its Division; the macro's
//!   `const` assertion fails compilation otherwise.
//! - Refuses an unnamed node or a dangling edge when `Graph()` folds the
//!   assembly (`Result<Connective, String>`).
//!
//! ## Limits
//!
//! - Does not reject duplicate material or provider keys; `Connective::Fold`
//!   deduplicates nodes instead.

Compositional::Element_Assembly! {
	Name: "Vine",

	Materials: [
		("Protocol", Notation, "Encode", "message", "frame"),

		("Client", Exchange, "Stream", "request", "response"),

		("Server", Exchange, "Deliver", "frame", "response"),

		("Policy", Formation, "Constrain", "rule", "decision")
	],

	Requires: ["socket"],

	Provides: ["protocol"],
}
