//! # Template: the Element index card for Vine
//!
//! ## Contract
//!
//! - `Emoji`: the emoji the index card leads with.
//! - `Template(<Model>) -> impl View`: renders the card as `(Emoji) "`
//!   `[**Name**](URL)"` from `TemplateCore::Model::TemplateCoreModelRow`.
//! - `MUST` take the name and URL from `Model.Name` and `Model.URL`; the
//!   Element does not hand-type them.
//! - Refuses a hand-typed name or link: both come from the supplied `Model`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not escape Markdown syntax in `Model.Name` or `Model.URL` itself;
//!   Topcoat escapes interpolated values as HTML.
//! - Does not write the index; `Maintain Template` collects this file through
//!   `Grammar::Template!` and feeds the model.
//! - Does not validate that the URL resolves.

/// The emoji this Element's index card leads with.
pub const Emoji: &str = "🌿";

/// Render this Element's index card from `Model`.
pub fn Template(Model: &Model) -> impl View + use<'_> {

	let cx = Cx::new();

	view! {
		(Emoji) " [**" (Model.Name.clone()) "**](" (Model.URL.clone()) ")"
	}
}

use topcoat::{
	context::Cx,
	view::{View, view},
};

use ::TemplateCore::Model::TemplateCoreModelRow as Model;
