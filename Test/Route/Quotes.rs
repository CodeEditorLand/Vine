//! # Route::Quotes: extracts double-quoted strings in order

/// All double-quoted strings in one chunk, in order.
pub(super) fn Fn(Chunk:&str) -> Vec<String> {

	let mut Out = Vec::new();

	let mut Rest = Chunk;

	while let Some((_, After)) = Rest.split_once('"') {
		let Some((Value, Tail)) = After.split_once('"') else {
			break;
		};

		Out.push(Value.to_string());

		Rest = Tail;
	}

	Out
}
