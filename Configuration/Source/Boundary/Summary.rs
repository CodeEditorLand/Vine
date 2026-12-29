//! # Vine::Boundary::Summary: the boundary report shape
//!
//! ## Contract
//!
//! - `Struct`: the product-plane boundary report fields.
//! - `Passed::Fn`: whether every product-plane boundary condition holds.
//! - `Detail::Fn`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - A plain data shape; the `Report` scan fills it and `Check` reads
//!   `Passed::Fn`.

pub mod Detail;

pub mod Passed;

/// Product-plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Product source files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps:Vec<String>,

	/// Local classification ledgers that must live in Water instead.
	pub Local_Ledgers:Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades:Vec<String>,

	/// File names recorded in the typed `WaterEmitState` rows for the Vine
	/// generated tree (`Vine/Configuration/Generated`).
	pub Generated_Manifest:Vec<String>,

	/// Recorded emit-state entries with no file on disk.
	pub Generated_Missing:Vec<String>,

	/// Files in `Configuration/Generated` not recorded in the emit state.
	pub Generated_Untracked:Vec<String>,

	/// Generated files that do not carry a generated marker.
	pub Generated_Unmarked:Vec<String>,

	/// `ExtHostRPC/<Shape>` handler rows in `Configuration/Generated/RPC.rs`.
	pub Generated_Rows:usize,

	/// Generated handler rows whose surface is not a `ProductTile` or
	/// `Classified` row in `RouteState.json`.
	pub Unpromoted_Rows:Vec<String>,

	/// `states.ProductTile` count in the Water switch ledger.
	pub Switch_ProductTiles:usize,

	/// `ExtHostRPC/*` `ProductTile` surfaces with no generated handler row.
	pub Unemitted_ProductTiles:Vec<String>,

	/// `rpc` method entries in `Configuration/Generated/Water.proto`.
	pub Proto_RPCs:usize,

	/// Generated contract mismatches between `RPC.rs` shape rows and
	/// `Water.proto` `rpc` entries.
	pub Proto_Mismatches:Vec<String>,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared:bool,
}
