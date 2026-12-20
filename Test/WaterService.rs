//! # Vine::Test::WaterService: generated dispatch consumes the handler rows
//!
//! ## Contract
//!
//! - `Outcome_Matches_Provider_Model`: proves `Outcome` returns `""` for
//!   `Discard`, `Relay:<Surface>`, `Native:<Surface>` and
//!   `Passthrough:<Surface>` for anything else (the
//!   `Parity::Replay::Replay_One` model).
//! - `Route_Unknown_Surface_Is_Not_Found`: proves `Route` returns
//!   `Status::not_found` naming the surface when no generated row exists.
//! - `Route_Generated_Row_Returns_Provider_Outcome`: proves a generated row
//!   routes to its provider outcome with an empty payload.
//! - `Route_Refuses_Surface_Mismatch`: proves `Route` answers
//!   `Status::invalid_argument` naming `Surface_Mismatch:<Method>:<Claimed>`
//!   when the request claims another non-empty surface.
//! - `Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2`: proves a
//!   second generated trait method (the last added shape) dispatches through
//!   `Route` to its row outcome.
//! - `Generated_Trait_Methods_Dispatch_To_Rows`: proves the distinct
//!   `Water.proto` rpc surfaces (a per-method `<Shape>__<method>` keys to
//!   `ExtHostRPC/<Shape>`) equal the generated `RPC.rs` rows and each routes to
//!   that row's provider outcome, and that a trait method compiled from the
//!   generated dispatch impl answers through `Route`.
//!
//! ## Limits
//!
//! - Requires `Water_Generated`; compiled out of the default feature set.
//! - Asserts the current provider model only: every row is `Passthrough` today,
//!   so the trait call asserts `Passthrough:<Surface>`; it follows the row
//!   provider once Water promotes concrete providers.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

use Vine::{
	WaterGenerated::RPC,
	WaterService::{Generated, Outcome, WaterService},
};

#[test]
fn Outcome_Matches_Provider_Model() {
	assert_eq!(Outcome("Discard", "X"), "");

	assert_eq!(Outcome("Relay", "X"), "Relay:X");

	assert_eq!(Outcome("Native", "X"), "Native:X");

	assert_eq!(Outcome("Passthrough", "X"), "Passthrough:X");

	assert_eq!(Outcome("Other", "X"), "Passthrough:X");
}

#[test]
fn Route_Unknown_Surface_Is_Not_Found() {
	let Result = futures::executor::block_on(WaterService::Route(
		"ExtHostRPC/UnknownShape",
		tonic::Request::new(Generated::RpcRequest::default()),
	));

	let Status = Result.expect_err("unknown surface");

	assert_eq!(Status.code(), tonic::Code::NotFound);

	assert!(
		Status.message().contains("Unknown_Surface:ExtHostRPC/UnknownShape"),
		"{}",
		Status.message()
	);
}

#[test]
fn Route_Generated_Row_Returns_Provider_Outcome() {
	let Row =
		RPC::Find("ExtHostRPC/ExtHostAiEmbeddingVectorShape").expect("row");

	let Response = futures::executor::block_on(WaterService::Route(
		Row.Surface,
		tonic::Request::new(Generated::RpcRequest::default()),
	))
	.expect("route");

	assert_eq!(Response.get_ref().error, Outcome(Row.Provider, Row.Surface));

	assert!(Response.get_ref().payload.is_empty());
}

#[test]
fn Route_Refuses_Surface_Mismatch() {
	let Mut = Generated::RpcRequest {
		surface:"ExtHostRPC/OtherShape".to_string(),

		..Default::default()
	};

	let Result = futures::executor::block_on(WaterService::Route(
		"ExtHostRPC/ExtHostAiEmbeddingVectorShape",
		tonic::Request::new(Mut),
	));

	let Status = Result.expect_err("mismatch refused");

	assert_eq!(Status.code(), tonic::Code::InvalidArgument);

	assert!(
		Status.message().contains(
			"Surface_Mismatch:ExtHostRPC/ExtHostAiEmbeddingVectorShape:ExtHostRPC/OtherShape"
		),
		"{}",
		Status.message()
	);
}

#[test]
fn Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2() {
	let Response = futures::executor::block_on(
		<WaterService as Generated::ext_host_rpc_server::ExtHostRpc>::main_thread_chat_agents_shape2(
			&WaterService,
			tonic::Request::new(Generated::RpcRequest::default()),
		),
	)
	.expect("trait dispatch");

	let Row = RPC::Find("ExtHostRPC/MainThreadChatAgentsShape2").expect("row");

	assert_eq!(
		Response.get_ref().error,
		Outcome(Row.Provider, Row.Surface)
	);
}

#[test]
fn Generated_Trait_Methods_Dispatch_To_Rows() {
	let Proto = std::fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Configuration")
			.join("Generated")
			.join("Water.proto"),
	)
	.expect("read Water.proto");

	let Rpcs:Vec<String> = Proto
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

	for Name in Rpcs.iter() {
		let Shape = Name.split("__").next().unwrap_or(Name);

		Surfaces.insert(format!("ExtHostRPC/{}", Shape));
	}

	assert_eq!(
		Surfaces.len(),
		RPC::COUNT,
		"distinct rpc surfaces vs generated rows"
	);

	for Surface in Surfaces.iter() {
		let Row = RPC::Find(Surface)
			.unwrap_or_else(|| panic!("missing row for {Surface}"));

		let Response = futures::executor::block_on(WaterService::Route(
			Surface,
			tonic::Request::new(Generated::RpcRequest::default()),
		))
		.expect("route");

		assert_eq!(
			Response.get_ref().error,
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
