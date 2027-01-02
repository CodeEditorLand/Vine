//! # Vine::Server::Notification::Actions::Support::Batch::Estimate: bounded size estimate
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> usize`: bounded size estimate for a JSON value (text plus
//!   structural overhead) without serialising it again.
//!
//! ## Limits
//!
//! - An approximation, not the encoded byte length.

/// A bounded size estimate for a JSON value, for byte budgets.
///
/// It counts the text and the structural overhead without serialising the value
/// a second time.
pub fn Fn(Value: &serde_json::Value) -> usize {
	match Value {
		serde_json::Value::Null => 4,

		serde_json::Value::Bool(_) => 5,

		serde_json::Value::Number(_) => 8,

		serde_json::Value::String(Text) => Text.len() + 2,

		serde_json::Value::Array(Items) => {
			2 + Items.len() + Items.iter().map(Fn).sum::<usize>()
		},

		serde_json::Value::Object(Field) => {
			2 + Field
				.iter()
				.map(|(Key, Value)| Key.len() + Fn(Value) + 4)
				.sum::<usize>()
		},
	}
}
