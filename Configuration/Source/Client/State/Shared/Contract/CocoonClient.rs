//! # Client::State::Shared::Contract::CocoonClient: the pooled gRPC client type
//!
//! ## Contract
//!
//! - `Type`: `CocoonServiceClient<tonic::transport::Channel>`.
//!
//! ## Limits
//!
//! - A type alias only; no connection policy of its own.

use crate::Generated::cocoon_service_client::CocoonServiceClient;

/// Cocoon gRPC client over a tonic transport channel.
pub type Type = CocoonServiceClient<tonic::transport::Channel>;
