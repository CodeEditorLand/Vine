//! # DescriptorMain: publish the protocol descriptor as JSON
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: reads the embedded
//!   descriptor through `Protocol::Files`, maps its services, methods,
//!   messages, fields and enums to plain JSON values under schema
//!   `Vine.Protocol.Descriptor/v1`, and writes the pretty document to the
//!   single path given as the first argument.
//! - `MUST NOT` require a protobuf library of a consumer: every value is a
//!   string, number or boolean.
//! - Refuses an argument count other than one, a descriptor with no service,
//!   and a descriptor with no message (`Result`; the argument slice `match` and
//!   the emptiness `match`).
//!
//! ## Limits
//!
//! - Does not create parent directories, and does not guarantee the write is
//!   atomic.
//!
//! Usage: `cargo run -p Vine --bin DescriptorMain -- <OutPath>`

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use serde_json::{Value, json};
use Vine::Protocol;

/// Write one descriptor document.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	let Arguments:Vec<String> = std::env::args().skip(1).collect();

	let [Out] = Arguments.as_slice() else {
		return Err("usage: DescriptorMain <OutPath>".into());
	};

	let Files = Protocol::Files();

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

	let Message:Vec<Value> = Protocol::Messages(&Files)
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
		(true, _) => return Err("the descriptor declares no service".into()),

		(_, true) => return Err("the descriptor declares no message".into()),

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

	let Text = serde_json::to_string_pretty(&Document)?;

	std::fs::write(Path::new(Out), format!("{Text}\n"))?;

	println!(
		"{Out}: {} services, {} methods, {} messages",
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
