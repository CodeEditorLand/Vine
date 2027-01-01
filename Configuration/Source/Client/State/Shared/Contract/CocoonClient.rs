//! # Client::State::Shared::Contract::CocoonClient: the pooled gRPC client type
//!
//! ## Contract
//!
//! - `ContractCocoonClient`: `CocoonServiceClient<tonic::transport::Channel>`.
//!
//! ## Limits
//!
//! - A type alias only; no connection policy of its own.

/// Cocoon gRPC client over a tonic transport channel.
pub type ContractCocoonClient = CocoonServiceClient<tonic::transport::Channel>;

use crate::Generated::cocoon_service_client::CocoonServiceClient;
