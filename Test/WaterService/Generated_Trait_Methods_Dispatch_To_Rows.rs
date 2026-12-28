//! # WaterService::Generated_Trait_Methods_Dispatch_To_Rows

#[test]
fn Fn() {

	let Proto = std::fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Configuration")
			.join("Generated")
			.join("Water.proto"),
	)
	.expect("read Water.proto");

	let RPCs:Vec<String> = Proto
		.lines()
		.filter_map(|Line| {
			let Trimmed = Line.trim();

			let Rest = Trimmed.strip_prefix("rpc ")?;

			let End = Rest.find('(')?;

			Some(Rest[..End].trim().to_string())
		})
		.collect();

	let mut Surfaces:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Name in RPCs.iter() {
		Surfaces.insert(format!(
			"ExtHostRPC/{}",

			Name.split("__").next().unwrap_or(Name)
		));
	}

	assert_eq!(
		Surfaces.len(),

		RPC::COUNT,

		"distinct rpc surfaces vs generated rows"
	);

	for Surface in Surfaces.iter() {
		let Row = RPC::Find(Surface)
			.unwrap_or_else(|| panic!("missing row for {Surface}"));

		assert_eq!(
			futures::executor::block_on(WaterService::Route(
				Surface,

				tonic::Request::new(Generated::RpcRequest::default()),
			))
			.expect("route")
			.get_ref()
			.error,

			Outcome(Row.Provider, Surface),

			"{Surface}"
		);
	}

	let Response = futures::executor::block_on(
		<WaterService as Generated::ext_host_rpc_server::ExtHostRpc>::ext_host_ai_embedding_vector_shape(
			&WaterService,

			tonic::Request::new(Generated::RpcRequest::default()),
		),
	)
	.expect("trait dispatch");

	let Row =
		RPC::Find("ExtHostRPC/ExtHostAiEmbeddingVectorShape").expect("row");

	assert_eq!(Response.get_ref().error, Outcome(Row.Provider, Row.Surface));
}

use std::path::Path;

use Vine::{
	WaterGenerated::RPC,
	WaterService::{Generated, Outcome::Fn as Outcome, WaterService},
};
