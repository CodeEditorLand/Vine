//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because `Export` needs
//!   `--Out`.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a descriptor with no service or no message, and a write or
//!   serialization failure (mechanism: `Result<(), String>`).
//!
//! ## Limits
//!
//! - Does not create parent directories, and does not guarantee the write is
//!   atomic.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Export` is a private helper used by the `Export`
//! arm alone.

use std::path::Path;

use serde_json::{Value, json};

use crate::CLI::Verb::Enum;

/// Write one descriptor document under schema `Vine.Protocol.Descriptor/v1`.
fn Export(Out:&Path) -> Result<(), String> {

	let Files = crate::Protocol::Files();

	let Service:Vec<Value> = Files
		.iter()
		.flat_map(|Each| Each.Services.iter())
		.map(|Each| {
			let Method:Vec<Value> = Each
				.Methods
				.iter()
				.map(|One| {
					json!({
						"ClientStreaming": One.ClientStreaming,
						"InputType": One.InputType,
						"Name": One.Name,
						"OutputType": One.OutputType,
						"ServerStreaming": One.ServerStreaming,
					})
				})
				.collect();

			json!({ "Method": Method, "Name": Each.Name })
		})
		.collect();

	let Message:Vec<Value> = crate::Protocol::Messages(&Files)
		.iter()
		.map(|Each| {
			let Field:Vec<Value> = Each
				.Field
				.iter()
				.map(|One| {
					json!({
						"JSONName": One.JSONName,
						"Label": One.Label,
						"Name": One.Name,
						"Number": One.Number,
						"Proto3Optional": One.Proto3Optional,
						"Type": One.Type,
						"TypeName": One.TypeName,
					})
				})
				.collect();

			json!({
				"Field": Field,
				"FullName": Each.FullName,
				"MapEntry": Each.MapEntry,
				"Name": Each.Name,
			})
		})
		.collect();

	let Enumeration:Vec<Value> = Files
		.iter()
		.flat_map(|Each| Each.Enums.iter())
		.map(|Each| {
			let Value:Vec<Value> = Each
				.Values
				.iter()
				.map(|(Name, Number)| json!({ "Name": Name, "Number": Number }))
				.collect();

			json!({ "FullName": Each.FullName, "Name": Each.Name, "Value": Value })
		})
		.collect();

	match (Service.is_empty(), Message.is_empty()) {
		(true, _) => {
			return Err(String::from("the descriptor declares no service"));
		},

		(_, true) => {
			return Err(String::from("the descriptor declares no message"));
		},

		_ => {},
	}

	let Document = json!({
		"Enum": Enumeration,
		"File": Files.iter().map(|Each| Each.Name.clone()).collect::<Vec<_>>(),
		"Message": Message,
		"Package": Files.iter().map(|Each| Each.Package.clone()).collect::<Vec<_>>(),
		"Schema": "Vine.Protocol.Descriptor/v1",
		"Service": Service,
	});

	let Text = serde_json::to_string_pretty(&Document)
		.map_err(|Cause| format!("descriptor serialize refused: {Cause}"))?;

	std::fs::write(Out, format!("{Text}\n"))
		.map_err(|Cause| format!("descriptor write refused: {Cause}"))?;

	println!(
		"{}: {} services, {} methods, {} messages",

		Out.display(),

		Document["Service"].as_array().map(|Each| Each.len()).unwrap_or(0),

		Document["Service"]
			.as_array()
			.map(|Each| {
				Each.iter()
					.map(|One| {
						One["Method"]
							.as_array()
							.map(|All| All.len())
							.unwrap_or(0)
					})
					.sum::<usize>()
			})
			.unwrap_or(0),

		Document["Message"].as_array().map(|Each| Each.len()).unwrap_or(0)
	);

	Ok(())
}

/// Dispatch one parsed verb to the helper that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the export fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		Some(Enum::Export { Out }) => Export(&Out),

		None => {
			Err(String::from(
				"DescriptorMain needs a verb: Export --Out <path>",
			))
		},
	}
}
