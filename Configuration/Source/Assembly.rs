//! # Vine::Assembly: the Vine Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Vine: the materials it implements and the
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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Vine implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New(
			"Protocol",
			Division::Notation,
			"Encode",
			"message",
			"frame",
		),
		Material::New(
			"Client",
			Division::Exchange,
			"Stream",
			"request",
			"response",
		),
		Material::New(
			"Server",
			Division::Exchange,
			"Deliver",
			"frame",
			"response",
		),
		Material::New(
			"Policy",
			Division::Formation,
			"Constrain",
			"rule",
			"decision",
		),
	]
}

/// The Division/Operation address of each material Vine implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Vine's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Vine",
		&Materials(),
		&["socket"],
		&["protocol"],
	)
}

/// Fold Vine's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
