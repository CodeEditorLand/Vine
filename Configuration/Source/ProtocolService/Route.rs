//! # Vine::ProtocolService::Route: route one call to its handler row
//!
//! ## Contract
//!
//! - `Fn(Surface, Request) -> Result<Response<RPCResponse>, Status>`: resolves
//!   the exact `ExtHostRPC/<Shape>` surface through the generated
//!   `ProtocolGenerated::RPC::Find` handler rows, returns `Status::not_found`
//!   for an unknown surface and `Status::invalid_argument` naming
//!   `Surface_Mismatch:<Method>:<Claimed>` when the request's own non-empty
//!   `surface` field disagrees with the method's surface, and otherwise answers
//!   with `Outcome::Fn(Row.Provider, Surface)` in `RPCResponse.error`.
//!
//! ## Limits
//!
//! - `payload` is always empty; no row has a concrete implementation yet.

impl ProtocolService {
	/// Route one call to the generated handler row for its exact surface.
	///
	/// # Errors
	///
	/// Returns `Status::not_found` when the surface has no generated row, and
	/// `Status::invalid_argument` when the request claims a different non-empty
	/// `surface`.
	pub async fn Route(
		Surface: &str,

		Request: tonic::Request<Generated::RpcRequest>,
	) -> Result<tonic::Response<Generated::RpcResponse>, tonic::Status> {
		let Claimed = Request.get_ref().surface.as_str();

		if !Claimed.is_empty() && Claimed != Surface {
			return Err(tonic::Status::invalid_argument(format!(
				"Surface_Mismatch:{}:{}",
				Surface, Claimed
			)));
		}

		let Some(Row) = crate::ProtocolGenerated::RPC::Find(Surface) else {
			return Err(tonic::Status::not_found(format!(
				"Unknown_Surface:{}",
				Surface
			)));
		};

		Ok(tonic::Response::new(Generated::RpcResponse {
			payload: String::new(),

			error: Outcome::Fn(Row.Provider, Surface),
		}))
	}
}

use super::{Generated, Outcome, ProtocolService};
