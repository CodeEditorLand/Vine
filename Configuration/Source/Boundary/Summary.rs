//! # Vine::Boundary::Summary: the boundary report shape
//!
//! ## Contract
//!
//! - `BoundarySummaryRow`: the product-plane boundary report fields.
//! - `Passed::Fn`: whether every product-plane boundary condition holds.
//! - `Detail::Fn`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - A plain data shape; the `Report` scan fills it and `Check` reads
//!   `Passed::Fn`.
//! - Classification: boundary report aggregate value; Container measurement
//!   report row conversion tracked as follow-up (BoundarySummaryKind).

pub mod Detail;

pub mod Passed;

/// Body of the product-plane boundary report Container row.
#[derive(Clone, Debug, Default)]
pub struct BoundarySummaryBody {
	/// Product source files scanned.
	pub Files_Scanned: usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs: Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source` by
	/// `Common::Boundary::Files::Research_Files::Fn`, excluding product source
	/// modules and product-owned allowed paths.
	pub Research_Files: Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps: Vec<String>,

	/// Local classification ledgers that must never live in the product tree.
	pub Local_Ledgers: Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades: Vec<String>,

	/// Sorted file names in the Vine generated tree
	/// (`Vine/Configuration/Generated`).
	pub Generated_Files: Vec<String>,

	/// Generated files that do not carry a generated marker.
	pub Generated_Unmarked: Vec<String>,

	/// `ExtHostRPC/<Shape>` handler rows in `Configuration/Generated/RPC.rs`.
	pub Generated_Rows: usize,

	/// `rpc` method entries in `Configuration/Generated/Protocol.proto`.
	pub Proto_RPCs: usize,

	/// Generated contract mismatches between `RPC.rs` shape rows and
	/// `Protocol.proto` `rpc` entries.
	pub Proto_Mismatches: Vec<String>,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared: bool,
}

// Kind subject for the product-plane boundary report.
// Kind subject for one boundary summary row.
Common::Define_Notice_Kind!(
	BoundarySummaryKind,
	"VineBoundarySummary",
	BoundarySummaryBody,
	Columns = [
		"Files_Scanned",
		"Forbidden_Refs",
		"Research_Files",
		"Research_Deps",
		"Local_Ledgers",
		"Facades",
		"Generated_Files",
		"Generated_Unmarked",
		"Generated_Rows",
		"Proto_RPCs",
		"Proto_Mismatches",
		"Plane_Declared"
	]
);

/// Canonical Container row for the product-plane boundary report.
pub type BoundarySummaryRow = Common::Notice::Container<BoundarySummaryKind>;
