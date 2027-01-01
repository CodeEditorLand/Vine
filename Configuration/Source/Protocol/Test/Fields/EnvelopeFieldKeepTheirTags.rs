//! # Vine::Protocol::Test::Fields::EnvelopeFieldKeepTheirTags: the Envelope fields keep their tags

#[test]
fn Fn() {
	let Files = Set();

	let Envelope = Messages(&Files)
		.into_iter()
		.find(|M| M.Body.Name == "Envelope")
		.expect("Envelope is declared");

	let Tags: Vec<(String, u32)> = Envelope
		.Body
		.Field
		.iter()
		.map(|F| (F.Body.Name.clone(), F.Body.Number))
		.collect();

	assert_eq!(
		Tags,
		vec![
			("notification".to_string(), 1),
			("request".to_string(), 2),
			("response".to_string(), 3),
			("cancel".to_string(), 4),
			("ChannelID".to_string(), 5),
		]
	);

	assert_eq!(Envelope.Body.Oneofs, vec!["payload".to_string()]);

	assert!(Envelope.Validate().is_ok());
}

use super::super::{
	super::Query::Messages::Fn as Messages,
	Support::Set::Fn as Set,
};
