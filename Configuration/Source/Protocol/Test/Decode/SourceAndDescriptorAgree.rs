//! # Vine::Protocol::Test::Decode::SourceAndDescriptorAgree: the hand-authored proto source and the compiled descriptor agree

/// The hand-authored `Proto/Vine.proto` and the compiled descriptor agree
/// on every top-level message, enum, service and method name.
#[test]
fn Fn() {
	let Source = include_str!("../../../../../Proto/Vine.proto");

	let mut Messages: Vec<String> = Vec::new();

	let mut Enums: Vec<String> = Vec::new();

	let mut Services: Vec<(String, Vec<String>)> = Vec::new();

	let mut Depth = 0i32;

	for Line in Source.lines() {
		let Code = Line.split("//").next().unwrap_or("");

		let Trim = Code.trim();

		if Depth == 0 {
			if let Some(Name) = Trim.strip_prefix("message ").and_then(|Rest| {
				Rest.strip_suffix('{').or_else(|| Rest.strip_suffix("{}"))
			}) {
				Messages.push(Name.trim().to_string());
			} else if let Some(Name) = Trim
				.strip_prefix("enum ")
				.and_then(|Rest| Rest.strip_suffix('{'))
			{
				Enums.push(Name.trim().to_string());
			} else if let Some(Name) = Trim
				.strip_prefix("service ")
				.and_then(|Rest| Rest.strip_suffix('{'))
			{
				Services.push((Name.trim().to_string(), Vec::new()));
			}
		} else if Depth == 1 {
			if let Some(Rest) = Trim.strip_prefix("rpc ") {
				if let Some(At) = Rest.find('(') {
					if let Some((_, Methods)) = Services.last_mut() {
						Methods.push(Rest[..At].trim().to_string());
					}
				}
			}
		}

		Depth +=
			Code.matches('{').count() as i32 - Code.matches('}').count() as i32;
	}

	let Files = Set();

	let mut Descriptor_Messages: Vec<String> = Files[0]
		.Body
		.Messages
		.iter()
		.map(|Message| Message.Body.Name.clone())
		.collect();

	let mut Descriptor_Enums: Vec<String> = Files[0]
		.Body
		.Enums
		.iter()
		.map(|Enumeration| Enumeration.Body.Name.clone())
		.collect();

	let mut Descriptor_Services: Vec<(String, Vec<String>)> = Files[0]
		.Body
		.Services
		.iter()
		.map(|Service| {
			(
				Service.Body.Name.clone(),
				Service
					.Body
					.Methods
					.iter()
					.map(|Method| Method.Body.Name.clone())
					.collect(),
			)
		})
		.collect();

	Messages.sort();

	Descriptor_Messages.sort();

	Enums.sort();

	Descriptor_Enums.sort();

	Services.sort();

	for (_, Methods) in Services.iter_mut() {
		Methods.sort();
	}

	Descriptor_Services.sort();

	for (_, Methods) in Descriptor_Services.iter_mut() {
		Methods.sort();
	}

	assert_eq!(Messages, Descriptor_Messages, "top-level messages");

	assert_eq!(Enums, Descriptor_Enums, "top-level enums");

	assert_eq!(Services, Descriptor_Services, "services and methods");
}

use super::super::Support::Set::Fn as Set;
