//! # Vine::Protocol::Test::Methods::StreamingMethodsAreDeclaredWithExpectedDirection: streaming methods are declared with the expected direction

#[test]
fn Fn() {
	let Files = Set();

	let Streams: Vec<(String, String, bool, bool)> = Methods(&Files)
		.into_iter()
		.filter(|(_, M)| M.Body.ClientStreaming || M.Body.ServerStreaming)
		.map(|(S, M)| {
			(S, M.Body.Name, M.Body.ClientStreaming, M.Body.ServerStreaming)
		})
		.collect();

	assert_eq!(Streams.len(), 4);

	for (Service, Name, Client, Server) in &Streams {
		println!(
			"stream: {}::{} client={} server={}",
			Service, Name, Client, Server
		);

		if Service == "RendererService" && Name == "Watch" {
			assert!(
				!*Client && *Server,
				"{}::{} must be server-streaming only",
				Service,
				Name
			);
		} else {
			assert!(
				*Client && *Server,
				"{}::{} is not bidirectional",
				Service,
				Name
			);
		}
	}

	assert!(Streams.iter().any(|(S, M, ..)| {
		S == "MountainService" && M == "OpenChannelFromCocoon"
	}));

	assert!(Streams.iter().any(|(S, M, ..)| {
		S == "CocoonService" && M == "OpenChannelFromMountain"
	}));

	assert!(
		Streams
			.iter()
			.any(|(S, M, ..)| { S == "RendererService" && M == "OpenStream" })
	);

	assert!(
		Streams
			.iter()
			.any(|(S, M, ..)| { S == "RendererService" && M == "Watch" })
	);
}

use super::super::{
	super::Query::Methods::Fn as Methods,
	Support::Set::Fn as Set,
};
