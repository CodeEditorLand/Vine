//! # Vine::Server::ConnectionLimit::LimitedConnection::ImplConnected: peer info
//!
//! ## Contract
//!
//! - Implements `tonic::transport::server::Connected` with `ConnectInfo =
//!   TcpConnectInfo`, delegating `connect_info` to the inner `TcpStream`.
//!
//! ## Limits
//!
//! - Does not alter the peer/local address reported to interceptors.

impl Connected for ConnectionLimitLimitedConnection {

	type ConnectInfo = TcpConnectInfo;

	fn connect_info(&self) -> Self::ConnectInfo {
		Connected::connect_info(&self.Inner)
	}
}

use tonic::transport::server::{Connected, TcpConnectInfo};

use super::ConnectionLimitLimitedConnection;
