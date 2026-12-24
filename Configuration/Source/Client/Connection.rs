//! # Client::Connection: pool connection, readiness and health
//!
//! ## Contract
//!
//! - Declares the connection modules: `CheckSideCarHealth`,
//!   `ConnectToSideCar`, `DisconnectFromSideCar`, `IsClientConnected`,
//!   `TryConnectSingle` and `WaitForClientConnection`.
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its behaviour.

pub mod CheckSideCarHealth;

pub mod ConnectToSideCar;

pub mod DisconnectFromSideCar;

pub mod IsClientConnected;

pub mod TryConnectSingle;

pub mod WaitForClientConnection;
