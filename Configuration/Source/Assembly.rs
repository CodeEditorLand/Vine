//! # Vine::Assembly: the Vine Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Vine: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Vine into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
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
