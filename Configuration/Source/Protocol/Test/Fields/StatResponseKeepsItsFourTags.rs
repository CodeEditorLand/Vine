//! # Vine::Protocol::Test::Fields::StatResponseKeepsItsFourTags: the StatResponse keeps its four tags

#[test]
fn Fn() {
	let Files = Set();

	let Stat = Messages(&Files)
		.into_iter()
		.find(|M| M.Name == "StatResponse")
		.expect("StatResponse is declared");

	let Tags:Vec<(String, u32, &'static str)> = Stat
		.Field
		.iter()
		.map(|F| (F.Name.clone(), F.Number, F.TypeName()))
		.collect();

	assert_eq!(
		Tags,
		vec![
			("IsFile".to_string(), 1, "bool"),
			("IsDirectory".to_string(), 2, "bool"),
			("Size".to_string(), 3, "uint64"),
			("Mtime".to_string(), 4, "uint64"),
		]
	);
}

use super::super::super::Query::Messages::Fn as Messages;

use super::super::Support::Set::Fn as Set;
