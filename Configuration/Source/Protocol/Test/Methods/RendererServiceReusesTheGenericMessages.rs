//! # Vine::Protocol::Test::Methods::RendererServiceReusesTheGenericMessages: the renderer surface is generic only

/// The renderer surface is generic only: every RPC reuses an existing
/// message, so no new typed message joins the protocol.
#[test]
fn Fn() {
	let Files = Set();

	let Renderer = Files[0]
		.Body
		.Services
		.iter()
		.find(|S| S.Body.Name == "RendererService")
		.expect("RendererService is declared");

	let Rows: Vec<(&str, &str, &str)> = Renderer
		.Body
		.Methods
		.iter()
		.map(|M| {
			(
				M.Body.Name.as_str(),
				M.Body.InputType.as_str(),
				M.Body.OutputType.as_str(),
			)
		})
		.collect();

	assert_eq!(
		Rows,
		vec![
			("Call", "Vine.GenericRequest", "Vine.GenericResponse"),
			("Notify", "Vine.GenericNotification", "Vine.Empty"),
			("Cancel", "Vine.CancelOperationRequest", "Vine.Empty"),
			("OpenStream", "Vine.Envelope", "Vine.Envelope"),
			("Watch", "Vine.GenericNotification", "Vine.Envelope"),
		]
	);

	assert_eq!(
		Files[0].Body.Messages.len(),
		182,
		"no new typed message was added for the renderer surface"
	);
}

use super::super::Support::Set::Fn as Set;
