//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of DescriptorMain verbs, one variant per command
//!   spelling (`Export`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `Export` helper owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The DescriptorMain verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {

	/// Write the protocol descriptor as a JSON document
	#[command(name = "Export")]
	Export {
		/// The path the descriptor document is written to
		#[arg(long = "Out", alias = "out")]
		Out:PathBuf,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
