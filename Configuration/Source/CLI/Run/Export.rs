//! # CLI::Run::Export: write the descriptor document
//!
//! ## Contract
//!
//! - `Fn(<Out>) -> Result<(), String>`: writes one descriptor document under
//!   schema `Vine.Protocol.Descriptor/v1` from `Protocol::Query::Files::Fn` and
//!   `Protocol::Query::Messages::Fn`.
//! - Refuses a descriptor with no service or no message, and a write or
//!   serialization failure.
//!
//! ## Limits
//!
//! - Does not create parent directories, and does not guarantee the write is
//!   atomic.

/// Write one descriptor document under schema `Vine.Protocol.Descriptor/v1`.
pub(super) fn Fn(Out:&Path) -> Result<(), String> {

	let Files = Files::Fn();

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

	let Message:Vec<Value> = Messages::Fn(&Files)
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

use std::path::Path;

use serde_json::{Value, json};

use crate::Protocol::Query::{Files, Messages};
