//! # Vine::Protocol::Test::Fields::EnvelopeFieldKeepTheirTags: the Envelope fields keep their tags

#[test]
fn Fn() {
	let Files = Set();

	let Envelope = Messages(&Files)
		.into_iter()
		.find(|M| M.Name == "Envelope")
		.expect("Envelope is declared");

	let Tags:Vec<(String, u32)> =
		Envelope.Field.iter().map(|F| (F.Name.clone(), F.Number)).collect();

	assert_eq!(
		Tags,
		vec![
			("notification".to_string(), 1),
			("request".to_string(), 2),
			("response".to_string(), 3),
			("cancel".to_string(), 4),
			("ChannelId".to_string(), 5),
		]
	);

	assert_eq!(Envelope.Oneofs, vec!["payload".to_string()]);
}

use super::super::super::Query::Messages::Fn as Messages;

use super::super::Support::Set::Fn as Set;
